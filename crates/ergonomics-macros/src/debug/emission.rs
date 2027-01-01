use super::{label, FieldOptions, FieldPolicy, Names, Shapes};
use proc_macro2::TokenStream;
use quote::quote;
use syn::{Data, DeriveInput, Fields, Ident, Index, LitStr, Member};

struct Shape {
    non_exhaustive: bool,
    named: bool,
}

pub(super) fn body(
    input: &DeriveInput,
    shapes: &Shapes<'_>,
    policies: &[FieldOptions],
    non_exhaustive: bool,
    named: bool,
    formatter: &Ident,
    names: &mut Names,
) -> TokenStream {
    let shape = Shape {
        non_exhaustive,
        named,
    };
    match &input.data {
        Data::Struct(data) => {
            let values = data
                .fields
                .iter()
                .enumerate()
                .zip(policies)
                .map(|((index, field), options)| {
                    let member = || {
                        field
                            .ident
                            .clone()
                            .map(Member::Named)
                            .unwrap_or_else(|| Member::Unnamed(Index::from(index)))
                    };
                    Some(match &options.policy {
                        FieldPolicy::Show => {
                            let member = member();
                            // Double-borrow the field so an unsized tail can be
                            // formatted through the sized reference's Debug impl.
                            quote!(&&self.#member)
                        }
                        FieldPolicy::Redact(marker) => redaction(marker, options, names),
                        FieldPolicy::Skip | FieldPolicy::Omit => return None,
                        FieldPolicy::Summary(path) => {
                            let member = member();
                            quote!(#path(&self.#member))
                        }
                    })
                })
                .collect::<Vec<_>>();
            format_fields(
                &label(&input.ident),
                &data.fields,
                values,
                policies,
                &shape,
                formatter,
                names,
            )
        }
        Data::Enum(data) if data.variants.is_empty() => quote!(match *self {}),
        Data::Enum(data) => {
            let mut remaining = policies;
            let arms = data
                .variants
                .iter()
                .zip(&shapes.items)
                .map(|(variant, selected)| {
                    let variant_name = &variant.ident;
                    if let Some(literal) = &selected.literal {
                        let pattern = match &variant.fields {
                            Fields::Named(_) => quote!(Self::#variant_name { .. }),
                            Fields::Unnamed(_) => quote!(Self::#variant_name(..)),
                            Fields::Unit => quote!(Self::#variant_name),
                        };
                        return quote!(&#pattern => #formatter.write_str(#literal),);
                    }
                    let (policies, rest) = remaining.split_at(variant.fields.len());
                    remaining = rest;
                    let mut patterns = Vec::new();
                    let mut values = Vec::new();
                    for options in policies {
                        match &options.policy {
                            FieldPolicy::Show => {
                                let binding = names.fresh("__ergonomics_debug_field");
                                patterns.push(quote!(ref #binding));
                                values.push(Some(quote!(&#binding)));
                            }
                            FieldPolicy::Redact(marker) => {
                                // No binding or access to a redacted payload.
                                patterns.push(quote!(_));
                                values.push(Some(redaction(marker, options, names)));
                            }
                            FieldPolicy::Skip | FieldPolicy::Omit => {
                                patterns.push(quote!(_));
                                values.push(None);
                            }
                            FieldPolicy::Summary(path) => {
                                let binding = names.fresh("__ergonomics_debug_field");
                                patterns.push(quote!(ref #binding));
                                values.push(Some(quote!(#path(#binding))));
                            }
                        }
                    }
                    let pattern = match &variant.fields {
                        Fields::Named(fields) => {
                            let members = fields.named.iter().map(|field| &field.ident);
                            quote!(Self::#variant_name { #(#members: #patterns,)* })
                        }
                        Fields::Unnamed(_) => quote!(Self::#variant_name(#(#patterns,)*)),
                        Fields::Unit => quote!(Self::#variant_name),
                    };
                    let body = format_fields(
                        &label(variant_name),
                        &variant.fields,
                        values,
                        policies,
                        &shape,
                        formatter,
                        names,
                    );
                    // An explicit outer reference resets match ergonomics before
                    // the ref bindings, supporting both Rust 2021 and Rust 2024.
                    quote!(&#pattern => { #body },)
                })
                .collect::<Vec<_>>();
            quote!(match self { #(#arms)* })
        }
        Data::Union(_) => unreachable!("validated struct or enum"),
    }
}

fn format_fields(
    name: &LitStr,
    fields: &Fields,
    values: Vec<Option<TokenStream>>,
    policies: &[FieldOptions],
    shape: &Shape,
    formatter: &Ident,
    names: &mut Names,
) -> TokenStream {
    let builder = names.fresh("__ergonomics_debug_builder");
    let finish = if shape.non_exhaustive
        || policies
            .iter()
            .any(|options| matches!(options.policy, FieldPolicy::Skip))
    {
        quote!(#builder.finish_non_exhaustive())
    } else {
        quote!(#builder.finish())
    };
    match fields {
        Fields::Unnamed(_)
            if !shape.named && !policies.iter().any(|options| options.flatten.is_some()) =>
        {
            let values = values
                .into_iter()
                .zip(policies)
                .filter_map(|(value, options)| value.map(|value| formatted(value, options)));
            quote! {
                let mut #builder = #formatter.debug_tuple(#name);
                #(#builder.field(#values);)*
                #finish
            }
        }
        Fields::Unit => quote!(#formatter.write_str(#name)),
        _ => {
            let statements =
                fields
                    .iter()
                    .zip(values)
                    .zip(policies)
                    .filter_map(|((field, value), options)| {
                        let value = value?;
                        if let Some(members) = &options.flatten {
                            let view = names.fresh("__ergonomics_debug_summary");
                            let labels = members.iter().map(label);
                            Some(quote! {
                                {
                                    let #view = #value;
                                    #(#builder.field(#labels, &&#view.#members);)*
                                }
                            })
                        } else {
                            let label = options.rename.clone().unwrap_or_else(|| {
                                label(field.ident.as_ref().expect("named field"))
                            });
                            let value = formatted(value, options);
                            Some(quote!(#builder.field(#label, #value);))
                        }
                    });
            quote! {
                let mut #builder = #formatter.debug_struct(#name);
                #(#statements)*
                #finish
            }
        }
    }
}

fn redaction(marker: &LitStr, options: &FieldOptions, names: &mut Names) -> TokenStream {
    if !options.unquoted {
        return quote!(&#marker);
    }
    let adapter = names.fresh("__ErgonomicsDebugRedaction");
    let formatter = names.fresh("__ergonomics_debug_redaction_formatter");
    quote!(&{
        struct #adapter;
        impl ::core::fmt::Debug for #adapter {
            fn fmt(&self, #formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                #formatter.write_str(#marker)
            }
        }
        #adapter
    })
}

fn formatted(value: TokenStream, options: &FieldOptions) -> TokenStream {
    if matches!(options.policy, FieldPolicy::Summary(_)) {
        quote!(&(#value))
    } else {
        value
    }
}
