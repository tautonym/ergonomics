//! Dispatch one supplied key without probing unrelated mappings.

use proc_macro2::TokenStream;
use quote::quote;
use syn::Type;

use super::super::{normalize, Model};

pub(super) fn expand(model: &Model, error_type: &Type) -> TokenStream {
    if !model.options.pair {
        return TokenStream::new();
    }
    let reserved = [&model.input.ident, &model.name, &model.error_name];
    let value_type = normalize::fresh_name(&model.generics, "__ErgonomicsPairValue", &reserved);
    let key = normalize::fresh_name(&model.generics, "__ergonomics_key", &[]);
    let value = normalize::fresh_name(&model.generics, "__ergonomics_input", &[]);
    let patch = normalize::fresh_name(&model.generics, "__ergonomics_patch", &[]);
    let result = normalize::fresh_name(&model.generics, "__ergonomics_result", &[]);
    let visibility = &model.input.vis;
    let arms = model.fields.iter().filter_map(|selected| {
        let mapping = selected.lookup.as_ref()?;
        let declared_key = &mapping.key;
        let parse = &mapping.parse;
        let field_type = &selected.field.ty;
        let slot = &selected.slot;
        Some(quote! {
            #declared_key => {
                let #result: ::core::result::Result<#field_type, #error_type> = #parse(
                    #declared_key,
                    ::core::convert::AsRef::<::core::primitive::str>::as_ref(&#value),
                );
                let mut #patch = Self::new();
                #patch.#slot = ::core::option::Option::Some(#result?);
                ::core::result::Result::Ok(::core::option::Option::Some(#patch))
            }
        })
    });
    quote! {
        /// Parse one declared key into a new patch without applying it.
        ///
        /// Unknown keys return `Ok(None)` without converting or parsing the value.
        /// A known key converts text and invokes its parser once, with the static
        /// declared key. Parsed `None` stages an explicit optional-field clear.
        /// The caller retains input ordering, duplicate policy, and validation.
        #visibility fn try_from_pair<#value_type>(
            #key: &::core::primitive::str,
            #value: #value_type,
        ) -> ::core::result::Result<::core::option::Option<Self>, #error_type>
        where
            #value_type: ::core::convert::AsRef<::core::primitive::str>,
        {
            match #key {
                #(#arms,)*
                _ => ::core::result::Result::Ok(::core::option::Option::None),
            }
        }
    }
}
