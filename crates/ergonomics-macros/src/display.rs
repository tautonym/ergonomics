//! Explicit, borrowed formatting of ordinary Rust declarations.

use proc_macro2::TokenStream;
use syn::DeriveInput;

pub(crate) fn expand(input: DeriveInput) -> syn::Result<TokenStream> {
    crate::formatting::expand_display(&input, "display")
}
