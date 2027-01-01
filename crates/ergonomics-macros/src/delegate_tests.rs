use proc_macro2::TokenStream;
use quote::ToTokens;
use syn::{ImplItem, ItemImpl};

fn expansion(args: &str, source: &str) -> syn::Result<TokenStream> {
    super::expand(args.parse().unwrap(), source.parse().unwrap())
}

fn implementation(args: &str, source: &str) -> ItemImpl {
    syn::parse2(expansion(args, source).unwrap()).unwrap()
}

fn rejected(args: &str, source: &str, expected: &str) {
    let error = expansion(args, source).unwrap_err();
    assert!(error.to_string().contains(expected), "{source}: {error}");
}

fn method(source: &str) -> syn::ImplItemFn {
    let output = implementation("to = inner", source);
    let ImplItem::Fn(method) = output.items.into_iter().next().unwrap() else {
        panic!("ordinary method")
    };
    method
}

fn compact(tokens: impl ToTokens) -> String {
    tokens
        .to_token_stream()
        .to_string()
        .split_whitespace()
        .collect()
}

#[path = "delegate_tests/attributes.rs"]
mod attributes;
#[path = "delegate_tests/emission.rs"]
mod emission;
#[path = "delegate_tests/mapping.rs"]
mod mapping;
#[path = "delegate_tests/options.rs"]
mod options;
#[path = "delegate_tests/pinned_emission.rs"]
mod pinned_emission;
#[path = "delegate_tests/pinned_options.rs"]
mod pinned_options;
#[path = "delegate_tests/pinned_receivers.rs"]
mod pinned_receivers;
#[path = "delegate_tests/signatures.rs"]
mod signatures;
#[path = "delegate_tests/trait_boundaries.rs"]
mod trait_boundaries;
#[path = "delegate_tests/traits.rs"]
mod traits;
