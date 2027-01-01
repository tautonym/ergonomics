use super::{expand, TokenStream};

pub(super) fn generated(input: TokenStream) -> syn::File {
    let input = syn::parse2(input).expect("valid Rust declaration");
    syn::parse2(expand(input).expect("supported With input")).expect("generated Rust syntax")
}

pub(super) fn implementation(file: &syn::File) -> &syn::ItemImpl {
    assert_eq!(file.items.len(), 1, "only one inherent impl is generated");
    match &file.items[0] {
        syn::Item::Impl(item) => {
            assert!(item.trait_.is_none());
            item
        }
        _ => panic!("expected inherent impl"),
    }
}

pub(super) fn method<'a>(file: &'a syn::File, name: &str) -> &'a syn::ImplItemFn {
    implementation(file)
        .items
        .iter()
        .find_map(|item| match item {
            syn::ImplItem::Fn(method) if method.sig.ident == name => Some(method),
            _ => None,
        })
        .expect("generated method")
}
