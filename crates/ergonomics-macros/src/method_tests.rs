use proc_macro2::TokenStream;
use quote::ToTokens;
use syn::{ImplItem, ImplItemFn, Item, ItemFn, ItemImpl};

#[path = "method_tests/async_methods.rs"]
mod async_methods;
#[path = "method_tests/emission.rs"]
mod emission;
#[path = "method_tests/generic_bounds.rs"]
mod generic_bounds;
#[path = "method_tests/generic_emission.rs"]
mod generic_emission;
#[path = "method_tests/generic_raw_lifetimes.rs"]
mod generic_raw_lifetimes;
#[path = "method_tests/generic_rejections.rs"]
mod generic_rejections;
#[path = "method_tests/opaque_outputs.rs"]
mod opaque_outputs;
#[path = "method_tests/rejections.rs"]
mod rejections;

fn expansion(args: &str, source: &str) -> syn::Result<TokenStream> {
    super::expand(args.parse().unwrap(), source.parse().unwrap())
}

fn generated(args: &str, source: &str) -> (ItemFn, ItemImpl, ImplItemFn) {
    let file: syn::File = syn::parse2(expansion(args, source).unwrap()).unwrap();
    assert_eq!(file.items.len(), 2, "one function and one inherent impl");
    let Item::Fn(function) = &file.items[0] else {
        panic!("retained function")
    };
    let Item::Impl(implementation) = &file.items[1] else {
        panic!("inherent impl")
    };
    assert_eq!(implementation.items.len(), 1);
    assert!(implementation.trait_.is_none());
    let ImplItem::Fn(method) = &implementation.items[0] else {
        panic!("ordinary method")
    };
    (function.clone(), implementation.clone(), method.clone())
}

fn rejected(args: &str, source: &str, message: &str) {
    let error = expansion(args, source).unwrap_err().to_string();
    assert!(error.contains(message), "{args}: {source}: {error}");
}

fn tokens(value: &impl ToTokens) -> String {
    value.to_token_stream().to_string()
}
