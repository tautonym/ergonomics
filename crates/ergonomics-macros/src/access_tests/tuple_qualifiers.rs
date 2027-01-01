use super::support::{bounds, implementation, methods};
use quote::ToTokens;

#[test]
fn tuple_const_getters_preserve_receiver_and_method_local_bounds() {
    let item = implementation(
        "pub(crate) struct View<'a, T: ?Sized, const N: usize>(
            #[get(name = borrowed, const_fn)] &'a T,
            #[get(name = bytes, copy, const_fn)] [u8; N],
            #[get(name = owned, copy, const_fn, receiver = self)] [u8; N],
        ) where T: 'a;",
    );
    assert_eq!(
        item.generics.where_clause.to_token_stream().to_string(),
        "where T : 'a"
    );
    let methods = methods(&item);
    assert!(methods.iter().all(|method| method.sig.constness.is_some()));
    assert!(methods
        .iter()
        .all(|method| method.vis.to_token_stream().to_string() == "pub (crate)"));
    assert!(methods[0].sig.receiver().unwrap().reference.is_some());
    assert!(methods[1].sig.receiver().unwrap().reference.is_some());
    assert!(methods[2].sig.receiver().unwrap().reference.is_none());
    assert!(bounds(methods[0]).is_empty());
    assert_eq!(bounds(methods[1]), ["[u8 ; N] : :: core :: marker :: Copy"]);
    assert_eq!(
        bounds(methods[2]),
        [
            "Self : :: core :: marker :: Copy",
            "[u8 ; N] : :: core :: marker :: Copy",
        ]
    );
}

#[test]
fn tuple_const_borrow_allows_an_unsized_tail_without_new_requirements() {
    let item = implementation("struct Tail<T: ?Sized>(u8, #[get(name = tail, const_fn)] T);");
    let method = methods(&item)[0];
    assert!(item.generics.where_clause.is_none());
    assert!(method.sig.constness.is_some());
    assert!(bounds(method).is_empty());
    assert_eq!(method.sig.output.to_token_stream().to_string(), "-> & T");
    assert_eq!(method.block.to_token_stream().to_string(), "{ & self . 1 }");
}

#[test]
fn tuple_docs_and_visibility_follow_each_selected_operation() {
    let item = implementation(
        "pub struct Tuple(u8, /// Original field documentation.
            #[get(name = read, vis = pub(crate))]
            #[into(name = take, vis = pub(self))] String);",
    );
    let methods = methods(&item);
    assert_eq!(methods[0].vis.to_token_stream().to_string(), "pub (crate)");
    assert_eq!(methods[1].vis.to_token_stream().to_string(), "pub (self)");
    for method in &methods {
        let attributes = &method.attrs;
        let text = quote::quote!(#(#attributes)*).to_string();
        assert!(text.contains("Original field documentation."));
        assert!(text.contains("`1`"));
    }
    assert!(methods[0]
        .attrs
        .iter()
        .any(|attr| attr.path().is_ident("must_use")));
    assert!(!methods[1]
        .attrs
        .iter()
        .any(|attr| attr.path().is_ident("must_use")));
}

#[test]
fn tuple_field_visibility_does_not_override_method_visibility() {
    let item = implementation(
        "pub struct Tuple(#[get(name = first)] u8, #[get(name = second)] pub(crate) u8,
                         #[into(name = take)] pub u8);",
    );
    assert!(methods(&item)
        .iter()
        .all(|method| method.vis.to_token_stream().to_string() == "pub"));
}

#[test]
fn tuple_qualifier_order_preserves_the_chosen_operation() {
    let first =
        implementation("struct Tuple(#[get(copy, const_fn, receiver = self, name = r#match)] u8);");
    let second =
        implementation("struct Tuple(#[get(name = r#match, receiver = self, const_fn, copy)] u8);");
    assert_eq!(
        first.to_token_stream().to_string(),
        second.to_token_stream().to_string()
    );
}
