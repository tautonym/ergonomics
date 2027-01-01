//! The group names one ordinary trait, with an optional Rust visibility.

use proc_macro2::Ident;
use syn::parse::{Parse, ParseStream};
use syn::Visibility;

pub(super) struct Options {
    pub visibility: Visibility,
    pub name: Ident,
}

impl Parse for Options {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let visibility = input.parse()?;
        let name = input.parse().map_err(|_| {
            input.error("extension requires a trait name, optionally preceded by visibility")
        })?;
        if !input.is_empty() {
            return Err(input.error(
                "extension accepts one trait name without arguments; declare generics on the impl",
            ));
        }
        Ok(Self { visibility, name })
    }
}
