use super::{expand_display, formatting_trait, is_transparent, parse_template, FormatTrait, Names};
use proc_macro2::{Span, TokenStream};
use syn::{Data, DeriveInput, LitStr};

fn expansion(source: &str) -> syn::Result<TokenStream> {
    expand_display(
        &syn::parse_str(source).expect("valid Rust declaration"),
        "display",
    )
}

#[path = "formatting_tests/templates.rs"]
mod templates;

#[path = "formatting_tests/bounds.rs"]
mod bounds;

#[path = "formatting_tests/validation.rs"]
mod validation;
