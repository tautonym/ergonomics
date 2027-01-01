use super::expand;
use proc_macro2::TokenStream;

fn expansion(source: &str) -> syn::Result<TokenStream> {
    expand(syn::parse_str(source).expect("valid Rust declaration"))
}

#[test]
fn unselected_fields_and_empty_named_structs_generate_nothing() {
    assert!(expansion("struct Nothing { value: String }")
        .unwrap()
        .is_empty());
    assert!(expansion("struct Empty {}").unwrap().is_empty());
}

#[test]
fn supported_shapes_expand_to_parseable_inherent_impls() {
    for source in [
        "pub struct Record { #[get(deref)] name: String, #[get(copy)] flag: bool, #[get(clone)] client: Arc<Client>, #[get] #[into] bytes: Vec<u8> }",
        "pub(crate) struct Borrowed<'a, T: ?Sized, const N: usize> where T: 'a { #[get] value: &'a T, #[get(copy)] tag: [u8; N] }",
        "struct Recursive { #[get] #[into] next: Option<Box<Self>> }",
        "struct Projection<T: Trait> { #[get(clone)] #[into] value: T::Item }",
        "struct Unsized<T: ?Sized> { #[get(deref)] #[into] value: T }",
        "struct Raw { #[get] #[into] r#type: u8, #[get(name = r#match, clone)] value: Vec<u8> }",
    ] {
        syn::parse2::<syn::ItemImpl>(expansion(source).unwrap()).unwrap();
    }
}

#[test]
fn clone_names_are_explicit_and_into_does_not_imply_a_getter() {
    let output =
        expansion("struct Value { #[get(clone)] label: String, #[into] payload: Vec<u8> }")
            .unwrap()
            .to_string();
    assert!(output.contains("fn clone_label"));
    assert!(output.contains("fn into_payload"));
    assert!(!output.contains("fn label"));
    assert!(!output.contains("fn payload"));
}

#[test]
fn rejects_unknown_duplicate_and_conflicting_field_options() {
    for (source, message) in [
        (
            "struct Value { #[get(mut)] value: u8 }",
            "unknown get option; expected `name`, `copy`, `clone`, or `deref`",
        ),
        (
            "struct Value { #[into(copy)] value: u8 }",
            "unknown into option",
        ),
        (
            "struct Value { #[get(copy, clone)] value: u8 }",
            "getter modes cannot be combined; choose one of `copy`, `clone`, or `deref`",
        ),
        (
            "struct Value { #[get(deref, deref)] value: u8 }",
            "duplicate getter mode `deref`",
        ),
        (
            "struct Value { #[get(name = value, name = field)] value: u8 }",
            "duplicate get `name` option",
        ),
        (
            "struct Value { #[into(name = value, name = field)] value: u8 }",
            "duplicate into `name` option",
        ),
        (
            "struct Value { #[get] #[get(copy)] value: u8 }",
            "use one #[get(...)] attribute",
        ),
        (
            "struct Value { #[into] #[into] value: u8 }",
            "use one #[into(...)] attribute",
        ),
        (
            "struct Value { #[get(copy = true)] value: u8 }",
            "`copy` is a flag",
        ),
        (
            "struct Value { #[get(clone())] value: u8 }",
            "`clone` is a flag",
        ),
        (
            "struct Value { #[get = value] value: u8 }",
            "expected #[get]",
        ),
        (
            "struct Value { #[into = value] value: u8 }",
            "expected #[into]",
        ),
    ] {
        let error = expansion(source).unwrap_err().to_string();
        assert!(error.contains(message), "{source}: {error}");
    }
}

#[test]
fn diagnoses_collisions_across_getters_and_projections() {
    for source in [
        "struct Value { #[get(name = same)] first: u8, #[into(name = same)] second: u8 }",
        "struct Value { #[get(name = into_value)] #[into] value: u8 }",
        "struct Value { #[get(clone)] value: u8, #[get] clone_value: u8 }",
        "struct Value { #[get(name = r#value)] first: u8, #[get(name = value)] second: u8 }",
    ] {
        assert!(expansion(source)
            .unwrap_err()
            .to_string()
            .contains("would generate"));
    }
}

#[test]
fn shape_and_container_annotations_have_focused_errors() {
    for (source, message) in [
        ("struct Unit;", "structs with named fields"),
        ("enum Choice { One }", "structs with named fields"),
        (
            "union Either { first: u8, second: u16 }",
            "structs with named fields",
        ),
        (
            "#[repr(packed)] struct Packed { #[get] value: u8 }",
            "#[repr(packed)]",
        ),
        (
            "#[repr(C, packed(2))] struct Packed { #[get(copy)] value: u32 }",
            "#[repr(packed)]",
        ),
        ("#[get] struct Value { value: u8 }", "on individual fields"),
        ("#[into] struct Value { value: u8 }", "on individual fields"),
    ] {
        let error = expansion(source).unwrap_err().to_string();
        assert!(error.contains(message), "{source}: {error}");
    }
}

#[test]
fn only_selected_fields_are_checked_for_remaining_conditional_attributes() {
    assert!(expansion("struct Value { #[cfg(any())] unselected: u8 }")
        .unwrap()
        .is_empty());
    for source in [
        "struct Value { #[get] #[cfg(any())] value: u8 }",
        "struct Value { #[into] #[cfg_attr(any(), allow(dead_code))] value: u8 }",
    ] {
        assert!(expansion(source)
            .unwrap_err()
            .to_string()
            .contains("conditional attributes"));
    }
}

#[path = "access_tests/optional.rs"]
mod optional;
#[path = "access_tests/optional_errors.rs"]
mod optional_errors;
#[path = "access_tests/qualifiers.rs"]
mod qualifiers;
#[path = "access_tests/support.rs"]
mod support;
#[path = "access_tests/visibility.rs"]
mod visibility;

#[path = "access_tests/tuple.rs"]
mod tuple;
#[path = "access_tests/tuple_errors.rs"]
mod tuple_errors;
#[path = "access_tests/tuple_qualifiers.rs"]
mod tuple_qualifiers;
