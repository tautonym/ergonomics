use super::*;

const TRAITS: [OrderingTrait; 2] = [OrderingTrait::PartialOrd, OrderingTrait::Ord];

fn expansion(source: &str, selected: OrderingTrait) -> syn::File {
    syn::parse2(expand(syn::parse_str(source).unwrap(), selected).unwrap()).unwrap()
}

fn implementation(file: &syn::File) -> &syn::ItemImpl {
    let [syn::Item::Impl(implementation)] = file.items.as_slice() else {
        panic!("exactly the selected standard trait implementation is emitted");
    };
    implementation
}

fn method(file: &syn::File) -> &syn::ImplItemFn {
    let [syn::ImplItem::Fn(method)] = implementation(file).items.as_slice() else {
        panic!("exactly one ordinary trait method is emitted");
    };
    method
}

fn body(file: &syn::File) -> String {
    method(file).block.to_token_stream().to_string()
}

fn predicates(file: &syn::File) -> Vec<String> {
    implementation(file)
        .generics
        .where_clause
        .iter()
        .flat_map(|clause| &clause.predicates)
        .map(|predicate| quote!(#predicate).to_string())
        .collect()
}

fn error(source: &str, selected: OrderingTrait) -> String {
    expand(syn::parse_str(source).unwrap(), selected)
        .unwrap_err()
        .to_string()
}

#[path = "ordering_tests/comparisons.rs"]
mod comparisons;

#[path = "ordering_tests/discriminants.rs"]
mod discriminants;

#[path = "ordering_tests/bounds.rs"]
mod bounds;

#[path = "ordering_tests/validation.rs"]
mod validation;
