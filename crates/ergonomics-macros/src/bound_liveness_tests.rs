use super::*;
use quote::ToTokens;
use syn::{parse_quote, DeriveInput};

fn proof(source: &str) -> (syn::ItemConst, syn::ItemTrait, syn::ItemImpl) {
    let input: DeriveInput = syn::parse_str(source).unwrap();
    let item: syn::ItemConst = syn::parse2(expand(
        &input.ident,
        &input.generics,
        parse_quote!(__ErgonomicsExplicitBounds0),
    ))
    .unwrap();
    let syn::Expr::Block(block) = item.expr.as_ref() else {
        panic!("bound use stays inside an anonymous const");
    };
    let [syn::Stmt::Item(syn::Item::Trait(marker)), syn::Stmt::Item(syn::Item::Impl(implementation))] =
        block.block.stmts.as_slice()
    else {
        panic!("only a private marker and its implementation are emitted");
    };
    (item.clone(), marker.clone(), implementation.clone())
}

#[test]
fn the_allowance_is_limited_to_an_unnameable_marker_with_no_runtime_items() {
    let (item, marker, implementation) = proof("struct Owner<T>(T) where T: Policy, Self: Clone;");
    assert_eq!(item.ident, "_");
    assert!(matches!(item.vis, syn::Visibility::Inherited));
    assert!(item.attrs.is_empty());
    assert!(matches!(marker.vis, syn::Visibility::Inherited));
    assert!(marker.items.is_empty());
    assert_eq!(marker.attrs.len(), 1);
    assert_eq!(marker.attrs[0], parse_quote!(#[allow(dead_code)]));
    assert!(implementation.attrs.is_empty());
    assert!(implementation.items.is_empty());
    assert!(implementation.unsafety.is_none());
    assert_eq!(
        implementation.self_ty.to_token_stream().to_string(),
        "Owner < T >",
    );
}

#[test]
fn the_actual_owner_and_all_predicate_forms_remain_in_impl_scope() {
    let (_, _, implementation) = proof(
        "struct Owner<'a, T: ?Sized = str, const N: usize = 4>(&'a T) where Self: Source, <Self as Source>::Item: Policy, for<'b> &'b T: Borrowed<'a, N>, [u8; N]: Copy;",
    );
    assert_eq!(
        implementation.self_ty.to_token_stream().to_string(),
        "Owner < 'a , T , N >",
    );
    let mut expected: Generics = parse_quote!(<'a, T: ?Sized, const N: usize>);
    expected.where_clause = Some(parse_quote!(
        where Self: Source,
            <Self as Source>::Item: Policy,
            for<'b> &'b T: Borrowed<'a, N>,
            [u8; N]: Copy
    ));
    assert_eq!(implementation.generics, expected);
}
