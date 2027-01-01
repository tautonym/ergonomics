//! Emit a small companion with optional staged values and no inferred cloning.

use proc_macro2::TokenStream;
use quote::quote;

use super::{application, lookup, rejection, setters, Model};

pub(super) fn expand(model: &Model) -> syn::Result<TokenStream> {
    let name = &model.name;
    let visibility = &model.input.vis;
    let target = &model.target;
    let generics = &model.generics;
    let (impl_generics, type_generics, where_clause) = generics.split_for_impl();
    let storage = model.fields.iter().map(|selected| {
        let slot = &selected.slot;
        let ty = &selected.field.ty;
        quote!(#slot: ::core::option::Option<#ty>)
    });
    let empty = model.fields.iter().map(|selected| {
        let slot = &selected.slot;
        quote!(#slot: ::core::option::Option::None)
    });
    let is_empty = model.fields.iter().map(|selected| {
        let slot = &selected.slot;
        quote!(self.#slot.is_none())
    });
    let methods = model
        .fields
        .iter()
        .map(|field| setters::expand(model, field));
    let application = application::expand(model);
    let lookup = lookup::expand(model);
    let rejection = rejection::expand(model)?;
    let documentation = format!(
        "Selected replacements for `{}`.\n\nAn empty patch leaves all fields unchanged. Setters stage owned values; application consumes the patch and its owner. Only explicitly selected fields can change.",
        model.input.ident,
    );
    Ok(quote! {
        #[doc = #documentation]
        #[must_use = "a patch has no effect until it is applied"]
        #visibility struct #name #generics #where_clause {
            #(#storage,)*
            __ergonomics_marker: ::core::marker::PhantomData<fn() -> *const #target>,
        }

        impl #impl_generics #name #type_generics #where_clause {
            /// Create a patch that leaves every selected field unchanged.
            #visibility fn new() -> Self {
                Self {
                    #(#empty,)*
                    __ergonomics_marker: ::core::marker::PhantomData,
                }
            }

            /// Whether no field replacement has been staged.
            #visibility fn is_empty(&self) -> bool {
                #(#is_empty)&&*
            }

            #(#methods)*
            #application
            #lookup
        }

        impl #impl_generics ::core::default::Default for #name #type_generics #where_clause {
            fn default() -> Self {
                Self::new()
            }
        }

        #rejection
    })
}
