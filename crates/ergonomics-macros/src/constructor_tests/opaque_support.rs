use super::*;
use ::syn::{GenericParam, ImplItem, Item};

pub(super) fn expansion(source: &str) -> TokenStream {
    expand(TokenStream::new(), source.parse().unwrap()).unwrap()
}

pub(super) fn file(source: &str) -> syn::File {
    syn::parse2(expansion(source)).unwrap()
}

pub(super) fn implementation<'a>(file: &'a syn::File, name: &str) -> &'a ItemImpl {
    file.items
        .iter()
        .find_map(|item| match item {
            Item::Impl(value)
                if value
                    .items
                    .iter()
                    .any(|item| matches!(item, ImplItem::Fn(value) if value.sig.ident == name)) =>
            {
                Some(value)
            }
            _ => None,
        })
        .unwrap()
}

pub(super) fn method<'a>(file: &'a syn::File, name: &str) -> &'a syn::ImplItemFn {
    implementation(file, name)
        .items
        .iter()
        .find_map(|item| match item {
            ImplItem::Fn(value) if value.sig.ident == name => Some(value),
            _ => None,
        })
        .unwrap()
}

pub(super) fn generic_names(generics: &syn::Generics) -> Vec<String> {
    generics
        .params
        .iter()
        .map(|parameter| match parameter {
            GenericParam::Lifetime(value) => value.lifetime.ident.to_string(),
            GenericParam::Type(value) => value.ident.to_string(),
            GenericParam::Const(value) => value.ident.to_string(),
        })
        .collect()
}
