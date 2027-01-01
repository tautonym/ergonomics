use super::*;

fn expansion(source: &str, selected: OwnershipTrait) -> syn::ItemImpl {
    let file: syn::File =
        syn::parse2(expand(syn::parse_str(source).unwrap(), selected).unwrap()).unwrap();
    let syn::Item::Impl(implementation) = file.items.into_iter().next().unwrap() else {
        panic!("the selected standard trait implementation is emitted first");
    };
    implementation
}

fn error(source: &str, selected: OwnershipTrait) -> String {
    expand(syn::parse_str(source).unwrap(), selected)
        .unwrap_err()
        .to_string()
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

#[path = "ownership_tests/cloning.rs"]
mod cloning;

#[path = "ownership_tests/bounds.rs"]
mod bounds;

#[path = "ownership_tests/validation.rs"]
mod validation;
