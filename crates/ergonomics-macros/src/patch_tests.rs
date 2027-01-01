//! Parser and emission boundaries for the selected Patch surface.

use super::expand;
use proc_macro2::TokenStream;
use quote::quote;

#[path = "patch_tests/emission.rs"]
mod emission;
#[path = "patch_tests/lookup_emission.rs"]
mod lookup_emission;
#[path = "patch_tests/lookup_options.rs"]
mod lookup_options;
#[path = "patch_tests/lookup_syntax.rs"]
mod lookup_syntax;
#[path = "patch_tests/options.rs"]
mod options;
#[path = "patch_tests/pair_options.rs"]
mod pair_options;
#[path = "patch_tests/validation.rs"]
mod validation;

fn rejects(input: TokenStream, fragment: &str) {
    let input = syn::parse2(input).expect("Rust derive input");
    let error = expand(input).expect_err("unsupported Patch input");
    assert!(error.to_string().contains(fragment), "{error}");
}

fn generated(input: TokenStream) -> syn::File {
    let input = syn::parse2(input).expect("Rust derive input");
    syn::parse2(expand(input).expect("supported Patch input")).expect("generated Rust syntax")
}

fn methods<'a>(file: &'a syn::File, name: &str) -> Vec<&'a syn::ImplItemFn> {
    file.items
        .iter()
        .filter_map(|item| match item {
            syn::Item::Impl(item) if item.trait_.is_none() => Some(item),
            _ => None,
        })
        .filter(|item| match item.self_ty.as_ref() {
            syn::Type::Path(path) => path
                .path
                .segments
                .last()
                .is_some_and(|last| last.ident == name),
            _ => false,
        })
        .flat_map(|item| {
            item.items.iter().filter_map(|item| match item {
                syn::ImplItem::Fn(function) => Some(function),
                _ => None,
            })
        })
        .collect()
}
