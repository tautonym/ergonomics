use super::*;

#[allow(clippy::too_many_arguments)]
pub(super) fn setter_impl(
    builder: &Ident,
    helper: &Ident,
    vis: &Visibility,
    base_generics: &Generics,
    original_arguments: &[TokenStream],
    fields: &[InputField],
    state_names: &[Ident],
    slot_names: &[Ident],
    argument: &Ident,
    selected: usize,
    field: &InputField,
) -> TokenStream {
    let mut generics = base_generics.clone();
    for (index, state) in state_names.iter().enumerate() {
        if index != selected {
            generics.params.push(parse_quote!(#state));
        }
    }
    let missing_marker = field_marker(field);
    let input_slots = state_names
        .iter()
        .enumerate()
        .map(|(index, state)| {
            if index == selected {
                quote!(#helper::Missing<#helper::#missing_marker>)
            } else {
                quote!(#state)
            }
        })
        .collect::<Vec<_>>();
    let ty = &field.ty;
    let parameters = field.opaque.as_ref().map(|parameter| quote!(<#parameter>));
    let mut output_slots = input_slots.clone();
    output_slots[selected] = quote!(#helper::Set<#ty>);
    let input_type = builder_type(builder, original_arguments, &tuple(&input_slots));
    let output_type = builder_type(builder, original_arguments, &tuple(&output_slots));
    let (impl_generics, _, where_clause) = generics.split_for_impl();
    let method = &field.ident;
    let docs = &field.docs;
    let setter_doc = format!(
        "Supplies {} once. This method consumes the builder.",
        method.unraw()
    );

    let value_ty = field.optional_inner.as_ref().unwrap_or(ty);
    let parameter_ty = if field.into {
        quote!(impl ::core::convert::Into<#value_ty>)
    } else {
        quote!(#value_ty)
    };
    let converted = if field.into {
        quote!(::core::convert::Into::<#value_ty>::into(#argument))
    } else {
        quote!(#argument)
    };
    let stored = if field.optional_inner.is_some() {
        quote!(::core::option::Option::Some(#converted))
    } else {
        converted
    };
    let primary_body = setter_body(builder, helper, slot_names, selected, stored);

    let optional_method = field.optional_inner.as_ref().map(|_| {
        let maybe = format_ident!("maybe_{}", method.unraw(), span = method.span());
        let maybe_doc = format!(
            "Supplies an exact Option for {} once. Supplying None is explicit and suppresses any default.",
            method.unraw()
        );
        let body = setter_body(builder, helper, slot_names, selected, quote!(#argument));
        quote! {
            #[doc = #maybe_doc]
            #(#docs)*
            #[must_use]
            #[allow(non_snake_case)]
            #vis fn #maybe(self, #argument: #ty) -> #output_type {
                #body
            }
        }
    });

    // The input shape contains exactly one slot for every field.
    debug_assert_eq!(fields.len(), slot_names.len());
    quote! {
        impl #impl_generics #input_type #where_clause {
            #[doc = #setter_doc]
            #(#docs)*
            #[must_use]
            #[allow(non_snake_case)]
            #vis fn #method #parameters (self, #argument: #parameter_ty) -> #output_type {
                #primary_body
            }

            #optional_method
        }
    }
}

pub(super) fn setter_body(
    builder: &Ident,
    helper: &Ident,
    slot_names: &[Ident],
    selected: usize,
    value: TokenStream,
) -> TokenStream {
    let bindings = slot_names.iter().enumerate().map(|(index, slot)| {
        if index == selected {
            quote!(_)
        } else {
            quote!(#slot)
        }
    });
    let output = slot_names.iter().enumerate().map(|(index, slot)| {
        if index == selected {
            quote!(#helper::Set(#value))
        } else {
            quote!(#slot)
        }
    });
    quote! {
        let (#(#bindings,)*) = self.__ergonomics_state;
        #builder {
            __ergonomics_state: (#(#output,)*),
            __ergonomics_marker: ::core::marker::PhantomData,
        }
    }
}
