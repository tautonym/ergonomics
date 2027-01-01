//! Apply owned changes, preserving both inputs when authored validation rejects.

use proc_macro2::TokenStream;
use quote::quote;

use super::{rejection, Model};

pub(super) fn expand(model: &Model) -> TokenStream {
    let visibility = &model.input.vis;
    let owner = &model.owner;
    let binding = &model.binding;
    let target = &model.target;
    let swaps = model
        .fields
        .iter()
        .map(|selected| {
            let slot = &selected.slot;
            let field = &selected.field.ident;
            quote! {
                if let ::core::option::Option::Some(#binding) = self.#slot.as_mut() {
                    ::core::mem::swap(&mut #owner.#field, #binding);
                }
            }
        })
        .collect::<Vec<_>>();

    match &model.options.validate {
        None => quote! {
            /// Apply staged replacements to an owned value without validation.
            ///
            /// Replacements are installed in field declaration order. Replaced
            /// values are retained by the consumed patch and then dropped normally.
            #[must_use = "this method returns the updated value"]
            #visibility fn apply(mut self, mut #owner: #target) -> #target
            where
                #target: ::core::marker::Sized,
            {
                #(#swaps)*
                #owner
            }
        },
        Some(validate) => {
            let error = &model.error;
            let error_name = &model.error_name;
            let result_error = rejection::specialized_type(model);
            quote! {
                /// Apply staged replacements and validate the combined value once.
                ///
                /// On rejection, restore selected bindings and return the original
                /// owned value, staged patch, and error. Interior/external effects are
                /// not rolled back. A panic unwinds the consumed inputs normally.
                #visibility fn try_apply(mut self, mut #owner: #target)
                    -> ::core::result::Result<#target, #result_error>
                where
                    #target: ::core::marker::Sized,
                {
                    #(#swaps)*
                    match #validate(&#owner) {
                        ::core::result::Result::Ok(()) => ::core::result::Result::Ok(#owner),
                        ::core::result::Result::Err(#error) => {
                            #(#swaps)*
                            ::core::result::Result::Err(#error_name {
                                original: #owner,
                                patch: self,
                                error: #error,
                            })
                        }
                    }
                }
            }
        }
    }
}
