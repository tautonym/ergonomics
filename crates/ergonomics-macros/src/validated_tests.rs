//! Construction policy, diagnostic, and companion-generation tests.

use super::expand;
use proc_macro2::TokenStream;
use quote::{quote, ToTokens};

#[path = "validated_tests/emission.rs"]
mod emission;
#[path = "validated_tests/options.rs"]
mod options;
#[path = "validated_tests/validation.rs"]
mod validation;

fn rejects(input: TokenStream, fragment: &str) {
    let input = syn::parse2(input).expect("derive input syntax");
    let error = expand(input).expect_err("unsupported checked value");
    assert!(error.to_string().contains(fragment), "{error}");
}

fn generated(input: TokenStream) -> syn::File {
    let input = syn::parse2(input).expect("derive input syntax");
    syn::parse2(expand(input).expect("supported checked value")).expect("generated Rust syntax")
}

fn constructor(file: &syn::File) -> &syn::ImplItemFn {
    file.items
        .iter()
        .filter_map(|item| match item {
            syn::Item::Impl(item) if item.trait_.is_none() => Some(item),
            _ => None,
        })
        .flat_map(|item| &item.items)
        .find_map(|item| match item {
            syn::ImplItem::Fn(item) if item.sig.ident == "new" => Some(item),
            _ => None,
        })
        .expect("checked constructor")
}

fn companion(file: &syn::File) -> &syn::ItemStruct {
    file.items
        .iter()
        .find_map(|item| match item {
            syn::Item::Struct(item) => Some(item),
            _ => None,
        })
        .expect("owned rejection")
}
