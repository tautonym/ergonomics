use super::*;

pub(super) fn expand_error(input: &DeriveInput, cases: &[Case<'_>]) -> TokenStream {
    let mut names = Names::new(input);
    let helper_name = names.fresh("__ErgonomicsAsDynError");
    let helper_parameter = names.fresh("__ErgonomicsSource");
    let binding = names.fresh("__ergonomics_error_source");
    let mut generics = input.generics.clone();
    let mut predicates = PredicateSet::new(&generics);
    predicates.push(
        &mut generics,
        ::syn::parse_quote!(Self: ::core::fmt::Debug + ::core::fmt::Display),
    );
    let mut arms = Vec::new();
    let mut needs_source_helper = false;
    for case in cases {
        let pattern = case_pattern(case, &binding);
        let body = if let Some(source) = case.source {
            let field = case
                .fields
                .iter()
                .nth(source.field)
                .expect("selected source field");
            let field_type = &field.ty;
            let recursive = contains_owner(field_type, input);
            let (target, value) = match source.mode {
                SourceMode::Direct => (quote!(#field_type), quote!(#binding)),
                SourceMode::Deref => {
                    predicates.push(
                        &mut generics,
                        ::syn::parse_quote!(#field_type: ::core::ops::Deref),
                    );
                    (
                        quote!(<#field_type as ::core::ops::Deref>::Target),
                        quote!(<#field_type as ::core::ops::Deref>::deref(#binding)),
                    )
                }
            };
            if case.transparent {
                if !recursive {
                    predicates.push(
                        &mut generics,
                        ::syn::parse_quote!(#target: ::core::error::Error),
                    );
                }
                // Forwarding source() does not expose the inner wrapper as a
                // source object, so the inner Error itself need not be 'static.
                quote!(<#target as ::core::error::Error>::source(#value))
            } else {
                needs_source_helper = true;
                if recursive {
                    // An Error-bound on Box<Self> or Self creates a trait-solver
                    // cycle. The body is already inside this Error impl, while
                    // the lifetime requirement is still needed for a cause.
                    predicates.push(&mut generics, ::syn::parse_quote!(#target: 'static));
                } else {
                    predicates.push(&mut generics, ::syn::parse_quote!(#target: #helper_name));
                }
                quote!(::core::option::Option::Some(
                    <#target as #helper_name>::__ergonomics_as_dyn_error(#value)
                ))
            }
        } else {
            quote!(::core::option::Option::None)
        };
        arms.push(quote!(#pattern => #body));
    }
    let body = if cases.is_empty() {
        quote!(::core::option::Option::None)
    } else {
        quote!(match self { #(#arms,)* })
    };
    let name = &input.ident;
    let (impl_generics, type_generics, where_clause) = generics.split_for_impl();
    let implementation = quote! {
        impl #impl_generics ::core::error::Error for #name #type_generics #where_clause {
            fn source(&self) -> ::core::option::Option<&(dyn ::core::error::Error + 'static)> {
                #body
            }
        }
    };
    if needs_source_helper {
        let helper = source_helper(&helper_name, &helper_parameter);
        quote! {
            const _: () = {
                #helper
                #implementation
            };
        }
    } else {
        implementation
    }
}

pub(super) fn case_pattern(case: &Case<'_>, binding: &Ident) -> TokenStream {
    let path = match case.variant {
        Some(variant) => quote!(Self::#variant),
        None => quote!(Self),
    };
    match (case.fields, case.source) {
        (Fields::Unit, _) => path,
        (Fields::Named(_), None) => quote!(#path { .. }),
        (Fields::Unnamed(_), None) => quote!(#path(..)),
        (Fields::Named(fields), Some(source)) => {
            let name = fields.named[source.field]
                .ident
                .as_ref()
                .expect("named field");
            quote!(#path { #name: #binding, .. })
        }
        (Fields::Unnamed(fields), Some(source)) => {
            let patterns = (0..fields.unnamed.len()).map(|index| {
                if index == source.field {
                    quote!(#binding)
                } else {
                    quote!(_)
                }
            });
            quote!(#path(#(#patterns),*))
        }
    }
}

pub(super) fn expand_from(input: &DeriveInput, case: &Case<'_>, field: &Field) -> TokenStream {
    let field_type = &field.ty;
    let mut generics = input.generics.clone();
    let mut predicates = PredicateSet::new(&generics);
    // These are move requirements, not Error/Debug/Display requirements. In
    // particular a generic conversion remains usable even if its instance is
    // not an Error. DST declarations get From only for sized instances.
    predicates.push(
        &mut generics,
        ::syn::parse_quote!(Self: ::core::marker::Sized),
    );
    predicates.push(
        &mut generics,
        ::syn::parse_quote!(#field_type: ::core::marker::Sized),
    );
    let value = Names::new(input).fresh("__ergonomics_error_value");
    let path = match case.variant {
        Some(variant) => quote!(Self::#variant),
        None => quote!(Self),
    };
    let constructor = match case.fields {
        Fields::Named(_) => {
            let name = field.ident.as_ref().expect("named from field");
            quote!(#path { #name: #value })
        }
        Fields::Unnamed(_) => quote!(#path(#value)),
        Fields::Unit => unreachable!("from requires one field"),
    };
    let name = &input.ident;
    let (impl_generics, type_generics, where_clause) = generics.split_for_impl();
    quote! {
        impl #impl_generics ::core::convert::From<#field_type> for #name #type_generics #where_clause {
            fn from(#value: #field_type) -> Self {
                #constructor
            }
        }
    }
}

pub(super) fn source_helper(name: &Ident, parameter: &Ident) -> TokenStream {
    // The trait is local to an anonymous const, not a public runtime facade or
    // a dependency-name lookup. Sized causes coerce directly; standard erased
    // causes keep their original target object instead of wrapping its borrow.
    // Additional user error subtraits are deliberately not guessed or erased.
    // 'static is enforced by the only implementations below, not as a trait
    // superbound. A 'static superbound triggers Rust 1.88 outlives elaboration
    // failures for valid Self-qualified projections such as Select::Cause.
    quote! {
        trait #name: ::core::error::Error {
            fn __ergonomics_as_dyn_error(&self) -> &(dyn ::core::error::Error + 'static);
        }

        impl<#parameter: ::core::error::Error + 'static> #name
            for #parameter
        {
            fn __ergonomics_as_dyn_error(&self) -> &(dyn ::core::error::Error + 'static) {
                self
            }
        }

        impl #name for dyn ::core::error::Error + 'static {
            fn __ergonomics_as_dyn_error(&self) -> &(dyn ::core::error::Error + 'static) {
                self
            }
        }

        impl #name for dyn ::core::error::Error + ::core::marker::Send + 'static {
            fn __ergonomics_as_dyn_error(&self) -> &(dyn ::core::error::Error + 'static) {
                self
            }
        }

        impl #name for dyn ::core::error::Error + ::core::marker::Sync + 'static {
            fn __ergonomics_as_dyn_error(&self) -> &(dyn ::core::error::Error + 'static) {
                self
            }
        }

        impl #name
            for dyn ::core::error::Error + ::core::marker::Send + ::core::marker::Sync + 'static
        {
            fn __ergonomics_as_dyn_error(&self) -> &(dyn ::core::error::Error + 'static) {
                self
            }
        }
    }
}
