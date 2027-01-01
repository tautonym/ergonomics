use super::*;

fn expansion(source: &str) -> syn::ItemImpl {
    syn::parse2(expand(syn::parse_str(source).unwrap()).unwrap()).unwrap()
}

fn error(source: &str) -> String {
    expand(syn::parse_str(source).unwrap())
        .unwrap_err()
        .to_string()
}

fn method(implementation: &syn::ItemImpl) -> &syn::ImplItemFn {
    let [syn::ImplItem::Fn(method)] = implementation.items.as_slice() else {
        panic!("one Default method is generated");
    };
    method
}

fn body(implementation: &syn::ItemImpl) -> String {
    method(implementation).block.to_token_stream().to_string()
}

fn predicates(implementation: &syn::ItemImpl) -> Vec<String> {
    implementation
        .generics
        .where_clause
        .iter()
        .flat_map(|clause| &clause.predicates)
        .map(|predicate| quote!(#predicate).to_string())
        .collect()
}

#[path = "defaults_tests/construction.rs"]
mod construction;

#[path = "defaults_tests/bounds.rs"]
mod bounds;

#[path = "defaults_tests/initializers.rs"]
mod initializers;

#[path = "defaults_tests/validation.rs"]
mod validation;

#[path = "defaults_tests/shared.rs"]
mod shared;

#[path = "defaults_tests/shared_errors.rs"]
mod shared_errors;
