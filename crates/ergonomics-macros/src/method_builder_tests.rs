use proc_macro2::TokenStream;
use quote::quote;

use super::expand;

fn expansion(input: TokenStream) -> TokenStream {
    expand(TokenStream::new(), syn::parse2(input).unwrap()).unwrap()
}

fn rejection(input: TokenStream) -> String {
    expand(TokenStream::new(), syn::parse2(input).unwrap())
        .unwrap_err()
        .to_string()
}

fn file(input: TokenStream) -> syn::File {
    syn::parse2(expansion(input)).unwrap()
}

fn method(file: &syn::File, name: &str) -> syn::ImplItemFn {
    file.items
        .iter()
        .filter_map(|item| {
            let syn::Item::Impl(item) = item else {
                return None;
            };
            item.items.iter().find_map(|item| match item {
                syn::ImplItem::Fn(method) if method.sig.ident == name => Some(method.clone()),
                _ => None,
            })
        })
        .next()
        .unwrap()
}

#[path = "method_builder_tests/attributes.rs"]
mod attributes;
#[path = "method_builder_tests/emission.rs"]
mod emission;
#[path = "method_builder_tests/generics.rs"]
mod generics;
#[path = "method_builder_tests/opaque_inputs.rs"]
mod opaque_inputs;
#[path = "method_builder_tests/opaque_rejections.rs"]
mod opaque_rejections;
#[path = "method_builder_tests/rejections.rs"]
mod rejections;

#[test]
fn parses_generated_shared_method_items() {
    let tokens = expansion(quote! {
        impl Worker { #[builder] pub fn read(&self, count: usize) -> usize { count } }
    });
    syn::parse2::<syn::File>(tokens).unwrap();
}
