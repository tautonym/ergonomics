//! Borrowed record validation syntax and generated contract checks.

use super::expand;
use proc_macro2::TokenStream;
use quote::{quote, ToTokens};

#[path = "validate_tests/emission.rs"]
mod emission;
#[path = "validate_tests/options.rs"]
mod options;
#[path = "validate_tests/predicates.rs"]
mod predicates;
#[path = "validate_tests/validation.rs"]
mod validation;

fn rejects(input: TokenStream, fragment: &str) {
    let input = syn::parse2(input).expect("derive input syntax");
    let error = expand(input).expect_err("unsupported record validation");
    assert!(error.to_string().contains(fragment), "{error}");
}

fn generated(input: TokenStream) -> syn::File {
    let input = syn::parse2(input).expect("derive input syntax");
    syn::parse2(expand(input).expect("supported record validation")).expect("generated Rust syntax")
}

fn method(file: &syn::File) -> &syn::ImplItemFn {
    assert_eq!(file.items.len(), 1);
    let syn::Item::Impl(item) = &file.items[0] else {
        panic!("inherent impl");
    };
    assert!(item.trait_.is_none());
    assert_eq!(item.items.len(), 1);
    let syn::ImplItem::Fn(method) = &item.items[0] else {
        panic!("validation method");
    };
    method
}
