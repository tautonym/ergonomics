//! Read declared keys into a fresh typed patch through an explicit source callback.

use proc_macro2::TokenStream;
use quote::quote;

use super::{normalize, Model};

mod pair;
mod syntax;
pub(super) mod validation;

pub(super) fn expand(model: &Model) -> TokenStream {
    let Some(error_type) = &model.options.lookup else {
        return TokenStream::new();
    };
    let reserved = [&model.input.ident, &model.name, &model.error_name];
    let value_type = normalize::fresh_name(&model.generics, "__ErgonomicsLookupValue", &reserved);
    let lookup_type = normalize::fresh_name(&model.generics, "__ErgonomicsLookup", &reserved);
    let lookup = normalize::fresh_name(&model.generics, "__ergonomics_lookup", &[]);
    let patch = normalize::fresh_name(&model.generics, "__ergonomics_patch", &[]);
    let input = normalize::fresh_name(&model.generics, "__ergonomics_input", &[]);
    let result = normalize::fresh_name(&model.generics, "__ergonomics_result", &[]);
    let visibility = &model.input.vis;
    let pair = pair::expand(model, error_type);
    let reads = model.fields.iter().filter_map(|selected| {
        let mapping = selected.lookup.as_ref()?;
        let key = &mapping.key;
        let parse = &mapping.parse;
        let field_type = &selected.field.ty;
        let slot = &selected.slot;
        Some(quote! {
            if let ::core::option::Option::Some(#input) = #lookup(#key)? {
                let #result: ::core::result::Result<#field_type, #error_type> = #parse(
                    #key,
                    ::core::convert::AsRef::<::core::primitive::str>::as_ref(&#input),
                );
                #patch.#slot = ::core::option::Option::Some(#result?);
            }
        })
    });
    quote! {
        /// Read explicitly mapped keys into a new patch without applying it.
        ///
        /// Keys are looked up and present text parsed once in field order. Missing
        /// keys stage nothing. The first exact source or parser error drops staged
        /// values normally; no owner is consumed and validation is not invoked.
        /// Parsers receive the static key and a temporary borrowed text view.
        #visibility fn try_from_lookup<#value_type, #lookup_type>(mut #lookup: #lookup_type)
            -> ::core::result::Result<Self, #error_type>
        where
            #value_type: ::core::convert::AsRef<::core::primitive::str>,
            #lookup_type: ::core::ops::FnMut(&'static ::core::primitive::str)
                -> ::core::result::Result<::core::option::Option<#value_type>, #error_type>,
        {
            let mut #patch = Self::new();
            #(#reads)*
            ::core::result::Result::Ok(#patch)
        }

        #pair
    }
}
