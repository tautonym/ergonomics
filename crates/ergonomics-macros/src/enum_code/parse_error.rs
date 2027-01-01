//! A nameable, allocation-free failure for optional FromStr integration.

use super::{fresh_binding, DeriveInput, Ident, TokenStream};
use quote::quote;
use syn::ext::IdentExt;

pub(super) fn expand(input: &DeriveInput, name: &Ident) -> TokenStream {
    let visibility = &input.vis;
    let debug = name.to_string();
    let message = format!("unknown code for {}", input.ident.unraw());
    let formatter = fresh_binding(input, "__ergonomics_code_formatter");
    let documentation = format!(
        "An unknown string code for `{}`.\n\nThis error does not retain the input. Use `parse_code` and keep the original string when a domain error needs that value. Canonical codes are listed by the enum's `CODES` constant; aliases are accepted only on input.",
        input.ident.unraw(),
    );
    quote! {
        #[doc = #documentation]
        #visibility struct #name;

        impl ::core::fmt::Debug for #name {
            fn fmt(&self, #formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                ::core::fmt::Formatter::write_str(#formatter, #debug)
            }
        }

        impl ::core::fmt::Display for #name {
            fn fmt(&self, #formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                ::core::fmt::Formatter::write_str(#formatter, #message)
            }
        }

        impl ::core::error::Error for #name {}
    }
}
