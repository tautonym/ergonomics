use super::expansion;
use quote::ToTokens;
use syn::{ImplItem, ImplItemFn, ItemImpl};

pub(super) fn implementation(source: &str) -> ItemImpl {
    syn::parse2(expansion(source).unwrap()).unwrap()
}

pub(super) fn methods(item: &ItemImpl) -> Vec<&ImplItemFn> {
    item.items
        .iter()
        .map(|item| match item {
            ImplItem::Fn(method) => method,
            _ => panic!("expected only accessor methods"),
        })
        .collect()
}

pub(super) fn bounds(method: &ImplItemFn) -> Vec<String> {
    method
        .sig
        .generics
        .where_clause
        .iter()
        .flat_map(|clause| &clause.predicates)
        .map(|predicate| predicate.to_token_stream().to_string())
        .collect()
}
