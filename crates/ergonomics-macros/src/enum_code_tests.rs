//! Parser and generated-surface checks for explicit enum string codes.

use super::expand;
use proc_macro2::TokenStream;
use quote::{quote, ToTokens};

#[path = "enum_code_tests/catalog.rs"]
mod catalog;
#[path = "enum_code_tests/catalog_hygiene.rs"]
mod catalog_hygiene;
#[path = "enum_code_tests/catalog_options.rs"]
mod catalog_options;
#[path = "enum_code_tests/catalog_support.rs"]
mod catalog_support;
#[path = "enum_code_tests/emission.rs"]
mod emission;
#[path = "enum_code_tests/options.rs"]
mod options;
#[path = "enum_code_tests/validation.rs"]
mod validation;

fn rejects(input: TokenStream, fragment: &str) {
    let input = syn::parse2(input).expect("Rust derive input");
    let error = expand(input).expect_err("unsupported EnumCode input");
    assert!(error.to_string().contains(fragment), "{error}");
}

fn generated(input: TokenStream) -> syn::File {
    let input = syn::parse2(input).expect("Rust derive input");
    syn::parse2(expand(input).expect("supported EnumCode input")).expect("generated Rust syntax")
}

fn inherent(file: &syn::File) -> &syn::ItemImpl {
    file.items
        .iter()
        .find_map(|item| match item {
            syn::Item::Impl(item) if item.trait_.is_none() => Some(item),
            _ => None,
        })
        .expect("inherent API")
}

fn traits(file: &syn::File) -> Vec<String> {
    file.items
        .iter()
        .filter_map(|item| match item {
            syn::Item::Impl(item) => item
                .trait_
                .as_ref()
                .map(|(_, path, _)| path.segments.last().expect("trait path").ident.to_string()),
            _ => None,
        })
        .collect()
}
