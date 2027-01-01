use super::*;

pub(super) fn generated(source: TokenStream) -> syn::File {
    syn::parse2(expand(TokenStream::new(), source).unwrap()).unwrap()
}

pub(super) fn entry(file: &syn::File) -> (&ItemImpl, &syn::ImplItemFn) {
    for item in &file.items {
        if let syn::Item::Impl(implementation) = item {
            for item in &implementation.items {
                if let ImplItem::Fn(method) = item {
                    if method.sig.ident == "builder" {
                        return (implementation, method);
                    }
                }
            }
        }
    }
    panic!("expected a builder entry");
}

pub(super) fn schema(file: &syn::File) -> &syn::ItemStruct {
    file.items
        .iter()
        .find_map(|item| match item {
            syn::Item::Struct(item) => Some(item),
            _ => None,
        })
        .expect("generated builder type")
}

pub(super) fn text(value: impl quote::ToTokens) -> String {
    quote!(#value).to_string()
}

pub(super) fn parameters(generics: &syn::Generics) -> Vec<String> {
    generics
        .params
        .iter()
        .map(|parameter| match parameter {
            GenericParam::Lifetime(value) => value.lifetime.to_string(),
            GenericParam::Type(value) => value.ident.to_string(),
            GenericParam::Const(value) => value.ident.to_string(),
        })
        .collect()
}
