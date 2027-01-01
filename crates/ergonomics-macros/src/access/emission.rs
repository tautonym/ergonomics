//! Getter bodies and operation-local requirements.

use super::*;

pub(super) fn getter(
    field: &Field,
    field_name: &Member,
    field_label: &str,
    visibility: &syn::Visibility,
    method: &Ident,
    getter: &Getter,
) -> syn::Result<TokenStream> {
    let visibility = getter.visibility.as_ref().unwrap_or(visibility);
    let field_type = &field.ty;
    let field_docs = field
        .attrs
        .iter()
        .filter(|attribute| attribute.path().is_ident("doc"));

    // Requirements belong to this operation and the actual field type. An
    // Arc<T> clone getter need not require T: Clone, and copy getters must not
    // restrict unrelated borrowed methods. Only an explicit value receiver
    // adds an owner Copy requirement, so calling it never moves a Drop owner.
    let (output, bounds, body, description, must_use) = match getter.mode {
        GetterMode::Borrow => (
            quote!(&#field_type),
            TokenStream::new(),
            quote!(&self.#field_name),
            "Borrows the field without copying or cloning it.",
            "this method returns a borrowed field",
        ),
        GetterMode::Copy => (
            quote!(#field_type),
            if getter.receiver.is_some() {
                quote!(where Self: ::core::marker::Copy, #field_type: ::core::marker::Copy)
            } else {
                quote!(where #field_type: ::core::marker::Copy)
            },
            quote!(self.#field_name),
            if getter.receiver.is_some() {
                "Takes this Copy value by value and returns a copy of the field. Requires both the owner and field type to implement Copy."
            } else {
                "Returns a copy of the field. Requires the field type to implement Copy."
            },
            "this method returns a copied field",
        ),
        GetterMode::Clone => (
            quote!(#field_type),
            quote!(where #field_type: ::core::clone::Clone),
            quote!(<#field_type as ::core::clone::Clone>::clone(&self.#field_name)),
            "Clones the field once through its Clone implementation. That implementation may allocate or perform other work.",
            "this method returns a cloned field",
        ),
        GetterMode::Deref => (
            quote!(&<#field_type as ::core::ops::Deref>::Target),
            quote!(where #field_type: ::core::ops::Deref),
            quote!(<#field_type as ::core::ops::Deref>::deref(&self.#field_name)),
            "Borrows the field's Deref target through its Deref implementation. No clone is inserted.",
            "this method returns a borrowed Deref target",
        ),
        GetterMode::OptionRef => {
            // Core enum patterns reject lookalikes that could Deref-coerce into
            // Option::as_ref. Wildcards avoid capturing user-authored constants
            // or const generics through generated local pattern bindings.
            let inner = optional::inner(field_type, "option_ref")?;
            (
                quote!(::core::option::Option<&#inner>),
                TokenStream::new(),
                quote! {
                    match &self.#field_name {
                        ::core::option::Option::Some(_) => ::core::option::Option::as_ref(&self.#field_name),
                        ::core::option::Option::None => ::core::option::Option::None,
                    }
                },
                "Borrows the value inside an Option, preserving None. No copy or clone is inserted.",
                "this method returns an optional borrowed value",
            )
        }
        GetterMode::OptionDeref => {
            let inner = optional::inner(field_type, "option_deref")?;
            (
                quote!(::core::option::Option<&<#inner as ::core::ops::Deref>::Target>),
                quote!(where #inner: ::core::ops::Deref),
                quote! {
                    match &self.#field_name {
                        ::core::option::Option::Some(_) => ::core::option::Option::as_deref(&self.#field_name),
                        ::core::option::Option::None => ::core::option::Option::None,
                    }
                },
                "Borrows the optional value's Deref target, preserving None. Calls Deref exactly once for Some and never for None. No clone is inserted.",
                "this method returns an optional borrowed Deref target",
            )
        }
    };
    let documentation = format!("Accesses `{field_label}`.\n\n{description}");
    let const_token = getter.const_fn.map(|_| quote!(const));
    let receiver = if getter.receiver.is_some() {
        quote!(self)
    } else {
        quote!(&self)
    };
    Ok(quote! {
        #(#field_docs)*
        #[doc = #documentation]
        #[must_use = #must_use]
        #[allow(non_snake_case)]
        #visibility #const_token fn #method(#receiver) -> #output #bounds {
            #body
        }
    })
}
