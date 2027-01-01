use super::expand;
use proc_macro2::TokenStream;
use quote::{quote, ToTokens};
use syn::{ImplItem, ImplItemFn, Item, ItemImpl, ItemTrait, TraitItem, TraitItemFn};

#[path = "extension_tests/async_attributes.rs"]
mod async_attributes;
#[path = "extension_tests/async_structure.rs"]
mod async_structure;
#[path = "extension_tests/async_validation.rs"]
mod async_validation;
#[path = "extension_tests/attributes.rs"]
mod attributes;
#[path = "extension_tests/opaque_outputs.rs"]
mod opaque_outputs;
#[path = "extension_tests/structure.rs"]
mod structure;
#[path = "extension_tests/validation.rs"]
mod validation;

fn expanded(args: TokenStream, input: TokenStream) -> (ItemTrait, ItemImpl) {
    let file: syn::File = syn::parse2(expand(args, input).unwrap()).unwrap();
    assert_eq!(
        file.items.len(),
        2,
        "one trait and one impl, without helpers"
    );
    let mut items = file.items.into_iter();
    let Item::Trait(declaration) = items.next().unwrap() else {
        panic!("expected trait declaration");
    };
    let Item::Impl(implementation) = items.next().unwrap() else {
        panic!("expected trait implementation");
    };
    (declaration, implementation)
}

fn declaration_method(declaration: &ItemTrait, index: usize) -> &TraitItemFn {
    let TraitItem::Fn(method) = &declaration.items[index] else {
        panic!("expected trait method");
    };
    assert!(method.default.is_none());
    assert!(method.semi_token.is_some());
    method
}

fn implementation_method(implementation: &ItemImpl, index: usize) -> &ImplItemFn {
    let ImplItem::Fn(method) = &implementation.items[index] else {
        panic!("expected implementation method");
    };
    method
}

fn error(args: TokenStream, input: TokenStream) -> String {
    expand(args, input).unwrap_err().to_string()
}

fn text(tokens: &impl ToTokens) -> String {
    tokens.to_token_stream().to_string()
}
