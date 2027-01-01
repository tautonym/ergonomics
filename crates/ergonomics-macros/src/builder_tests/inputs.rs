use super::*;

#[test]
fn expands_to_parseable_rust_for_empty_and_generic_structs() {
    for source in [
        "struct Empty {}",
        "pub struct Request<'a, T: ?Sized, const N: usize> where T: 'a { value: &'a T, bytes: [u8; N], note: Option<&'a str> }",
        "struct Defaults<T = u8, const N: usize = 2> { value: T, values: [u8; N] }",
    ] {
        syn::parse2::<syn::File>(expansion(source).unwrap()).unwrap();
    }
}

#[test]
fn validates_option_and_attribute_conflicts() {
    for (source, expected) in [
        (
            "struct Bad { #[builder(required, default)] item: u8 }",
            "required and default",
        ),
        (
            "struct Bad { #[builder(required, into)] item: Option<String> }",
            "required Option",
        ),
        (
            "struct Bad { #[builder(into, into)] item: String }",
            "duplicate builder into",
        ),
        (
            "struct Bad { #[builder(magic)] item: u8 }",
            "unknown builder option",
        ),
        ("struct Bad { build: u8 }", "generated build()"),
        (
            "struct Bad { name: Option<String>, maybe_name: u8 }",
            "method maybe_name",
        ),
        ("#[repr(C, packed(2))] struct Bad { item: u32 }", "packed"),
        ("struct Bad(u8);", "named fields"),
    ] {
        let error = expansion(source).unwrap_err().to_string();
        assert!(error.contains(expected), "{error}");
    }
}

#[test]
fn recognizes_only_the_declared_option_spellings() {
    for spelling in [
        "Option<u8>",
        "core::option::Option<u8>",
        "::std::option::Option<u8>",
        "(Option<u8>)",
        "((::core::option::Option<u8>))",
    ] {
        assert!(option_inner(&syn::parse_str::<Type>(spelling).unwrap()).is_some());
    }
    for spelling in [
        "Optional<u8>",
        "some::Option<u8>",
        "&Option<u8>",
        "(some::Option<u8>)",
        "(&Option<u8>)",
        "(::Option<u8>)",
        "(Option<u8>,)",
    ] {
        assert!(option_inner(&syn::parse_str::<Type>(spelling).unwrap()).is_none());
    }
}

#[test]
fn invisible_type_groups_preserve_option_recognition() {
    let grouped = |ty| {
        Type::Group(syn::TypeGroup {
            group_token: Default::default(),
            elem: Box::new(ty),
        })
    };
    let optional = grouped(syn::parse_str("(Option<u8>)").unwrap());
    let inner = syn::parse_str::<Type>("u8").unwrap();
    assert_eq!(option_inner(&optional), Some(&inner));

    let unrelated = grouped(syn::parse_str("(some::Option<u8>)").unwrap());
    assert!(option_inner(&unrelated).is_none());
}

#[test]
fn self_references_are_normalized_before_emission() {
    let output = expansion(
        "struct Node<T> { #[builder(default = Self::empty())] child: Option<Box<Self>>, value: T }",
    )
    .unwrap()
    .to_string();
    assert!(output.contains("Node :: < T > :: empty"));
    assert!(!output.contains("Self :: empty"));
    syn::parse2::<syn::File>(output.parse().unwrap()).unwrap();
}

#[test]
fn nested_item_self_scopes_are_preserved() {
    let output = expansion(
        "struct Request { #[builder(default = { struct Local; impl Local { fn make() -> Self { Self } } let _ = Local::make(); 0 })] value: u8 }",
    )
    .unwrap()
    .to_string();
    assert!(output.contains("fn make () -> Self { Self }"));
    syn::parse2::<syn::File>(output.parse().unwrap()).unwrap();
}

#[test]
fn struct_fields_are_not_introduced_as_local_bindings() {
    let output = expansion("struct Request<const N: usize> { N: usize }")
        .unwrap()
        .to_string();
    assert!(!output.contains("let (N"));
    assert!(output.contains("Request { N : __ergonomics_value0 }"));
    syn::parse2::<syn::File>(output.parse().unwrap()).unwrap();
}

#[test]
fn opaque_self_references_are_rejected() {
    let error = expansion("struct Bad { #[builder(default = make!(Self))] value: u8 }")
        .unwrap_err()
        .to_string();
    assert!(error.contains("cannot rewrite Self inside macro input"));
}
