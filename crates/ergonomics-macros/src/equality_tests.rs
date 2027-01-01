use super::*;

const TRAITS: [EqualityTrait; 3] = [
    EqualityTrait::PartialEq,
    EqualityTrait::Eq,
    EqualityTrait::Hash,
];

fn expansion(source: &str, selected: EqualityTrait) -> syn::File {
    syn::parse2(expand(syn::parse_str(source).unwrap(), selected).unwrap()).unwrap()
}

fn implementation(file: &syn::File) -> &syn::ItemImpl {
    let syn::Item::Impl(implementation) = &file.items[0] else {
        panic!("the selected public trait implementation is emitted first");
    };
    implementation
}

fn error(source: &str, selected: EqualityTrait) -> String {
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

fn method(implementation: &syn::ItemImpl) -> &syn::ImplItemFn {
    let [syn::ImplItem::Fn(method)] = implementation.items.as_slice() else {
        panic!("exactly one ordinary trait method");
    };
    method
}

fn proof_impl(file: &syn::File) -> &syn::ItemImpl {
    let syn::Item::Const(proof) = &file.items[1] else {
        panic!("Eq field validation is scoped to an anonymous const");
    };
    assert_eq!(proof.ident, "_");
    let syn::Expr::Block(block) = proof.expr.as_ref() else {
        panic!("the Eq proof has a block scope");
    };
    let [syn::Stmt::Item(syn::Item::Trait(_)), syn::Stmt::Item(syn::Item::Impl(check))] =
        block.block.stmts.as_slice()
    else {
        panic!("the proof contains only a private trait and its implementation");
    };
    check
}

#[path = "equality_tests/comparison.rs"]
mod comparison;

#[path = "equality_tests/hashing.rs"]
mod hashing;

#[path = "equality_tests/bounds.rs"]
mod bounds;

#[path = "equality_tests/validation.rs"]
mod validation;
