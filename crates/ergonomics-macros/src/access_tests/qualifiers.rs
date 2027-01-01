use super::expansion;
use super::support::{bounds, implementation, methods};
use quote::ToTokens;
use syn::ItemImpl;

#[test]
fn const_getters_keep_receiver_contracts_and_operation_local_bounds() {
    let item = implementation(
        "pub struct View<'a, T: ?Sized, const N: usize> where T: 'a {
            #[get(const_fn)] borrowed: &'a T,
            #[get(copy, const_fn)] bytes: [u8; N],
            #[get(copy, const_fn, receiver = self)] owned: [u8; N],
        }",
    );
    assert_eq!(
        item.generics.where_clause.to_token_stream().to_string(),
        "where T : 'a"
    );
    assert!(!item.generics.to_token_stream().to_string().contains("Copy"));
    let methods = methods(&item);
    assert_eq!(methods.len(), 3);
    for method in &methods {
        assert!(method.sig.constness.is_some());
        assert_eq!(method.vis.to_token_stream().to_string(), "pub");
    }
    assert!(methods[0].sig.receiver().unwrap().reference.is_some());
    assert_eq!(
        methods[0].sig.output.to_token_stream().to_string(),
        "-> & & 'a T"
    );
    assert!(bounds(methods[0]).is_empty());
    assert!(methods[1].sig.receiver().unwrap().reference.is_some());
    assert_eq!(bounds(methods[1]), ["[u8 ; N] : :: core :: marker :: Copy"]);
    assert!(methods[2].sig.receiver().unwrap().reference.is_none());
    assert_eq!(
        bounds(methods[2]),
        [
            "Self : :: core :: marker :: Copy",
            "[u8 ; N] : :: core :: marker :: Copy",
        ]
    );
}

#[test]
fn qualifier_order_and_names_do_not_change_the_selected_operation() {
    let first = expansion(
        "struct Value { #[get(copy, const_fn, receiver = self, name = r#match)] r#type: u8 }",
    )
    .unwrap();
    let second = expansion(
        "struct Value { #[get(name = r#match, receiver = self, const_fn, copy)] r#type: u8 }",
    )
    .unwrap();
    assert_eq!(first.to_string(), second.to_string());
    let item: ItemImpl = syn::parse2(first).unwrap();
    let method = methods(&item)[0];
    assert_eq!(method.sig.ident.to_string(), "r#match");
    assert_eq!(
        method.block.to_token_stream().to_string(),
        "{ self . r#type }"
    );
}

#[test]
fn value_receivers_do_not_implicitly_enable_const_or_change_other_getters() {
    let item = implementation(
        "struct Value {
            #[get(copy, receiver = self)] owned: u8,
            #[get(copy)] shared: u8,
            #[get] #[into] payload: String,
            #[get(clone)] cloned: String,
            #[get(deref)] view: String,
        }",
    );
    let methods = methods(&item);
    assert_eq!(methods.len(), 6);
    assert!(methods.iter().all(|method| method.sig.constness.is_none()));
    assert!(methods[0].sig.receiver().unwrap().reference.is_none());
    assert!(methods[1].sig.receiver().unwrap().reference.is_some());
    assert_eq!(bounds(methods[1]), ["u8 : :: core :: marker :: Copy"]);
    assert!(bounds(methods[2]).is_empty());
    assert!(methods[3].sig.receiver().unwrap().reference.is_none());
    assert_eq!(
        bounds(methods[3]),
        [
            "Self : :: core :: marker :: Sized",
            "String : :: core :: marker :: Sized",
        ]
    );
    for method in &methods[4..] {
        assert!(method.sig.receiver().unwrap().reference.is_some());
        assert!(bounds(method)
            .iter()
            .all(|bound| !bound.starts_with("Self")));
    }
}

#[test]
fn const_borrows_keep_unsized_and_associated_field_types_exact() {
    for (source, output) in [
        (
            "struct Tail<T: ?Sized> { #[get(const_fn)] value: T }",
            "-> & T",
        ),
        (
            "struct Associated<P: Source> { #[get(const_fn)] value: P::Value }",
            "-> & P :: Value",
        ),
        (
            "struct Recursive { #[get(const_fn)] next: Option<Box<Self>> }",
            "-> & Option < Box < Self > >",
        ),
    ] {
        let item = implementation(source);
        let method = methods(&item)[0];
        assert_eq!(method.sig.output.to_token_stream().to_string(), output);
        assert!(bounds(method).is_empty());
        assert!(method.sig.constness.is_some());
    }
}

#[test]
fn new_qualifiers_keep_field_docs_and_collision_checks() {
    let item = implementation(
        "pub(crate) struct Value { /// The stable protocol tag.
            #[get(copy, const_fn, receiver = self)] tag: u8,
        }",
    );
    let method = methods(&item)[0];
    assert_eq!(method.vis.to_token_stream().to_string(), "pub (crate)");
    let attributes = &method.attrs;
    let docs = quote::quote!(#(#attributes)*).to_string();
    assert!(docs.contains("The stable protocol tag."));
    assert!(docs.contains("Requires both the owner and field type to implement Copy."));
    assert!(docs.contains("must_use"));

    let error = expansion(
        "struct Value { #[get(copy, const_fn, receiver = self, name = into_tag)] #[into] tag: u8 }",
    )
    .unwrap_err();
    assert!(error
        .to_string()
        .contains("would generate `into_tag` more than once"));
}

#[path = "qualifier_errors.rs"]
mod errors;
