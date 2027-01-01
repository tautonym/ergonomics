use super::*;

/// Only Set<T> can satisfy a required input's extraction contract. The typed
/// private supertrait prevents an implementation for Missing<Field> even when
/// a downstream local type parameter would otherwise permit that impl under
/// the orphan rules. It also ties the supplied value to the exact field type.
pub(super) fn required_support(
    fields: &[InputField],
    owner: &Ident,
    finish_name: &str,
    diagnostic_messages: bool,
) -> TokenStream {
    let required = fields
        .iter()
        .filter(|field| field.required() && field.opaque.is_none())
        .collect::<Vec<_>>();
    if required.is_empty() {
        return TokenStream::new();
    }
    let traits = required.iter().map(|field| {
        let name = required_trait(field);
        let input = field.ident.unraw();
        let setter = &field.ident;
        let message =
            format!("cannot {finish_name} `{owner}`: required input `{input}` is missing");
        let label = format!("supply `.{setter}(...)` before `.{finish_name}()`");
        let diagnostic = diagnostic_messages.then(|| {
            quote! {
                #[diagnostic::on_unimplemented(message = #message, label = #label)]
            }
        });
        quote! {
            #diagnostic
            pub trait #name<T>: __required_private::Sealed<T> {
                fn resolve_required(self) -> T;
            }

            impl<T> #name<T> for Set<T> {
                fn resolve_required(self) -> T {
                    self.0
                }
            }
        }
    });
    quote! {
        mod __required_private {
            pub trait Sealed<T> {}

            impl<T> Sealed<T> for super::Set<T> {}
        }

        #(#traits)*
    }
}

pub(super) fn required_trait(field: &InputField) -> Ident {
    format_ident!(
        "Required_{}",
        field.ident.unraw(),
        span = field.ident.span()
    )
}

/// Return-position opaque types can capture every generic type parameter in
/// scope, including a generic required slot that contains a borrowed input.
/// Walking all nested types also finds Result<Owner, impl Error> and leaves any
/// uninspectable type macro on the original, conservative finalization path.
pub(super) fn output_is_opaque(ty: &Type) -> bool {
    struct OpaqueOutput(bool);

    impl VisitMut for OpaqueOutput {
        fn visit_type_impl_trait_mut(&mut self, _: &mut syn::TypeImplTrait) {
            self.0 = true;
        }

        fn visit_type_macro_mut(&mut self, _: &mut syn::TypeMacro) {
            self.0 = true;
        }
    }

    let mut output = ty.clone();
    let mut visitor = OpaqueOutput(false);
    visitor.visit_type_mut(&mut output);
    visitor.0
}

#[allow(clippy::too_many_arguments)]
pub(super) fn build_impl(
    builder: &Ident,
    helper: &Ident,
    vis: &Visibility,
    base_generics: &Generics,
    original_arguments: &[TokenStream],
    fields: &[InputField],
    state_names: &[Ident],
    slot_names: &[Ident],
    value_names: &[Ident],
    return_ty: &Type,
    finish: &TokenStream,
    finish_name: &str,
    is_async: bool,
    diagnose_required: bool,
    finish_attrs: TokenStream,
) -> TokenStream {
    let mut generics = base_generics.clone();
    let mut required_predicates: Vec<syn::WherePredicate> = Vec::new();
    let states = fields
        .iter()
        .zip(state_names)
        .map(|(field, state)| {
            let ty = &field.ty;
            if let Some(parameter) = &field.opaque {
                generics.params.push(GenericParam::Type(parameter.clone()));
                quote!(#helper::Set<#ty>)
            } else if field.required() && !diagnose_required {
                quote!(#helper::Set<#ty>)
            } else {
                generics.params.push(parse_quote!(#state));
                if field.required() {
                    let required = required_trait(field);
                    required_predicates.push(parse_quote!(#state: #helper::#required<#ty>));
                } else {
                    let predicate = match field.default {
                        Some(DefaultValue::Trait) => {
                            parse_quote!(#state: #helper::ResolveDefault<#ty>)
                        }
                        _ => parse_quote!(#state: #helper::Resolve<#ty>),
                    };
                    generics.make_where_clause().predicates.push(predicate);
                }
                quote!(#state)
            }
        })
        .collect::<Vec<_>>();
    let builder_type = builder_type(builder, original_arguments, &tuple(&states));
    let (impl_generics, _, where_clause) = generics.split_for_impl();
    let resolutions = fields
        .iter()
        .zip(state_names)
        .zip(slot_names)
        .zip(value_names)
        .map(|(((field, state), slot), value)| {
            let ty = &field.ty;
            let expression = match &field.default {
                None if diagnose_required && field.opaque.is_none() => {
                    let required = required_trait(field);
                    quote!(<#state as #helper::#required<#ty>>::resolve_required(#slot))
                }
                None => quote!(#slot.0),
                Some(DefaultValue::Trait) => {
                    quote!(<#state as #helper::ResolveDefault<#ty>>::resolve_default(#slot))
                }
                Some(DefaultValue::Optional) => {
                    quote!(
                        <#state as #helper::Resolve<#ty>>::resolve(
                            #slot,
                            || ::core::option::Option::None
                        )
                    )
                }
                Some(DefaultValue::Expression(expression)) => {
                    quote!(
                        <#state as #helper::Resolve<#ty>>::resolve(#slot, || #expression)
                    )
                }
            };
            quote_spanned!(field.span=> let #value: #ty = #expression;)
        });
    let method = Ident::new(finish_name, Span::mixed_site());
    let asyncness = is_async.then(syn::token::Async::default);
    let required_where =
        (!required_predicates.is_empty()).then(|| quote!(where #(#required_predicates,)*));
    let documentation = match (finish_name, is_async) {
        ("call", true) => "When polled, finalizes omitted inputs in declaration order, then calls and awaits the original function once.",
        ("call", false) => "Finalizes omitted inputs in declaration order, then calls the original function once.",
        _ => "Finalizes omitted inputs in declaration order, then constructs the value once.",
    };
    quote! {
        impl #impl_generics #builder_type #where_clause {
            #[doc = #documentation]
            #finish_attrs
            #vis #asyncness fn #method(self) -> #return_ty #required_where {
                let (#(#slot_names,)*) = self.__ergonomics_state;
                #(#resolutions)*
                #finish
            }
        }
    }
}
