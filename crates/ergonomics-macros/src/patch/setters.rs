//! Fluent replacements keep Option's unchanged/set/clear distinction explicit.

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::ext::IdentExt;

use super::{Model, SelectedField};

pub(super) fn expand(model: &Model, selected: &SelectedField) -> TokenStream {
    let visibility = &model.input.vis;
    let method = &selected.method;
    let slot = &selected.slot;
    let binding = &model.binding;
    let field = &selected.field;
    let field_type = &field.ty;
    let ty = selected.optional.as_ref().unwrap_or(field_type);
    let parameter = if selected.into {
        quote!(impl ::core::convert::Into<#ty>)
    } else {
        quote!(#ty)
    };
    let convert = selected
        .into
        .then(|| quote!(let #binding: #ty = ::core::convert::Into::into(#binding);));
    let replacement = if selected.optional.is_some() {
        quote!(::core::option::Option::Some(#binding))
    } else {
        quote!(#binding)
    };
    let docs = field
        .attrs
        .iter()
        .filter(|attribute| attribute.path().is_ident("doc"));
    let field_name = field.ident.as_ref().expect("selected named field").unraw();
    let documentation = format!(
        "Stage a replacement for `{field_name}`. A later setter for this field replaces the earlier staged value."
    );
    let optional = selected.optional.as_ref().map(|_| {
        let maybe = format_ident!("maybe_{}", method.unraw(), span = method.span());
        let clear = format_ident!("clear_{}", method.unraw(), span = method.span());
        let maybe_doc = format!(
            "Stage the complete Option for `{field_name}`. None means clear; omitting this setter means unchanged."
        );
        let clear_doc = format!("Stage clearing `{field_name}` to None.");
        quote! {
            #[doc = #maybe_doc]
            #[must_use = "this method returns the updated patch"]
            #visibility fn #maybe(mut self, #binding: #field_type) -> Self {
                self.#slot = ::core::option::Option::Some(#binding);
                self
            }

            #[doc = #clear_doc]
            #[must_use = "this method returns the updated patch"]
            #visibility fn #clear(mut self) -> Self {
                self.#slot = ::core::option::Option::Some(::core::option::Option::None);
                self
            }
        }
    });
    quote! {
        #(#docs)*
        #[doc = #documentation]
        #[must_use = "this method returns the updated patch"]
        #visibility fn #method(mut self, #binding: #parameter) -> Self {
            #convert
            self.#slot = ::core::option::Option::Some(#replacement);
            self
        }

        #optional
    }
}
