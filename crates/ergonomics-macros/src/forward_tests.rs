use proc_macro2::TokenStream;
use quote::ToTokens;
use syn::{ImplItem, ItemImpl};

fn expansion(args: &str, source: &str) -> syn::Result<TokenStream> {
    super::expand(args.parse().unwrap(), source.parse().unwrap())
}

fn implementation(args: &str, source: &str) -> ItemImpl {
    syn::parse2(expansion(args, source).unwrap()).unwrap()
}

fn rejected(args: &str, source: &str, message: &str) {
    let error = expansion(args, source).unwrap_err().to_string();
    assert!(error.contains(message), "{args}: {source}: {error}");
}

#[test]
fn signatures_become_methods_without_duplicating_authored_attributes() {
    let output = implementation(
        "fields = inner, copy",
        r#"impl Owner {
            /// Current attempt count.
            #[must_use = "read the count"]
            #[inline]
            pub(crate) const fn attempts(&self) -> u32;
        }"#,
    );
    let ImplItem::Fn(method) = &output.items[0] else {
        panic!("ordinary method")
    };
    assert_eq!(method.attrs.len(), 3);
    assert!(method.sig.constness.is_some());
    assert_eq!(method.vis.to_token_stream().to_string(), "pub (crate)");
    assert_eq!(method.sig.ident, "attempts");
    assert!(method.sig.generics.where_clause.is_none());
}

#[test]
fn ordinary_method_bodies_and_constants_remain_unchanged() {
    let source = r#"impl Owner {
        #[cfg(any())]
        #[deprecated(note = "legacy")]
        pub fn manual(&mut self) -> Result<(), Error> { self.validate()?; Ok(()) }
        const LIMIT: u32 = 9;
        pub fn attempts(&self) -> u32;
    }"#;
    let original: ItemImpl = syn::parse_str(source).unwrap();
    let output = implementation("fields = inner, copy", source);
    for index in [0, 1] {
        assert_eq!(output.items[index], original.items[index]);
    }
}

#[test]
fn handwritten_conditional_alternatives_are_left_for_rust_to_select() {
    let source = "impl Owner { #[cfg(any())] fn manual(&self) -> u32 { 1 } #[cfg(all())] fn manual(&self) -> u32 { 2 } fn value(&self) -> u32; }";
    let original: ItemImpl = syn::parse_str(source).unwrap();
    let output = implementation("fields = inner, copy", source);
    assert_eq!(output.items.len(), 3);
    assert_eq!(output.items[0], original.items[0]);
    assert_eq!(output.items[1], original.items[1]);
}

#[test]
fn authored_generic_bounds_and_lifetimes_are_preserved() {
    let source = "impl<'a, T: ?Sized, const N: usize> crate::Owner<'a, T, N> where T: 'a { pub const fn value<'s>(&'s self) -> &'s T where 'a: 's; }";
    let original: ItemImpl = syn::parse_str(source).unwrap();
    let output = implementation("fields = inner, borrow", source);
    assert_eq!(output.generics, original.generics);
    assert_eq!(output.self_ty, original.self_ty);
    let ImplItem::Fn(method) = &output.items[0] else {
        panic!("ordinary method")
    };
    assert_eq!(method.sig.generics.params.len(), 1);
    assert_eq!(
        method
            .sig
            .generics
            .where_clause
            .as_ref()
            .unwrap()
            .predicates
            .len(),
        1
    );
    assert_eq!(
        method.block.to_token_stream().to_string(),
        "{ & self . inner . value }"
    );
}

#[test]
fn copy_adds_only_the_by_value_owner_bound() {
    let output = implementation(
        "fields = inner, copy",
        "impl<T> Owner<T> { fn value(&self) -> T where T: Copy; #[forward(field = value)] fn owned(self) -> T where T: Copy; }",
    );
    let ImplItem::Fn(borrowed) = &output.items[0] else {
        panic!("borrowed")
    };
    let ImplItem::Fn(owned) = &output.items[1] else {
        panic!("owned")
    };
    let borrowed_bounds = &borrowed
        .sig
        .generics
        .where_clause
        .as_ref()
        .unwrap()
        .predicates;
    let owned_bounds = &owned.sig.generics.where_clause.as_ref().unwrap().predicates;
    assert_eq!(borrowed_bounds.len(), 1);
    assert_eq!(owned_bounds.len(), 2);
    assert_eq!(borrowed_bounds[0], owned_bounds[0]);
    assert_eq!(
        owned_bounds[1].to_token_stream().to_string(),
        "Self : :: core :: marker :: Copy"
    );
}

#[test]
fn elided_and_placeholder_output_lifetimes_stay_in_method_scope() {
    for output_type in ["&str", "Option<&str>", "Borrowed<'_>", "Borrowed"] {
        let output = implementation(
            "fields = inner, copy",
            &format!("impl Owner {{ fn value(&self) -> {output_type}; }}"),
        );
        let ImplItem::Fn(method) = &output.items[0] else {
            panic!("ordinary method")
        };
        assert!(method.sig.generics.where_clause.is_none());
    }
}

#[test]
fn nested_tuple_members_and_raw_names_have_ordinary_field_syntax() {
    for (args, source, path) in [
        (
            "fields = inner.0.0, borrow",
            "impl Owner { fn value(&self) -> &str; }",
            "self . inner . 0 . 0 . value",
        ),
        (
            "fields = 0.1, borrow",
            "impl Owner { #[forward(field = 0)] fn value(&self) -> &str; }",
            "self . 0 . 1 . 0",
        ),
        (
            "fields = r#match.0, borrow",
            "impl Owner { fn r#type(&self) -> &str; }",
            "self . r#match . 0 . r#type",
        ),
        (
            "fields = inner, borrow",
            "impl Owner { #[forward(field = r#type,)] fn value(&self) -> &str; }",
            "self . inner . r#type",
        ),
    ] {
        let output = implementation(args, source).to_token_stream().to_string();
        assert!(output.contains(path), "{output}");
        assert!(!output.contains("forward (field"));
    }
}

#[test]
fn duplicate_method_names_include_handwritten_methods_and_raw_names() {
    for source in [
        "impl Owner { fn value(&self) -> u32; fn value(&self) -> u32; }",
        "impl Owner { fn value(&self) -> u32 { 0 } fn value(&self) -> u32; }",
        "impl Owner { fn r#value(&self) -> u32; fn value(&self) -> u32; }",
    ] {
        rejected(
            "fields = inner, copy",
            source,
            "defines `value` more than once",
        );
    }
}

#[path = "forward_tests/options.rs"]
mod options;
#[path = "forward_tests/signatures.rs"]
mod signatures;
