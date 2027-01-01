use super::{expand, snake_case};
use proc_macro2::TokenStream;

fn expansion(source: &str) -> syn::Result<TokenStream> {
    expand(syn::parse_str(source).expect("valid Rust declaration"))
}

#[test]
fn empty_and_unselected_enums_generate_nothing() {
    assert!(expansion("enum Empty {}").unwrap().is_empty());
    assert!(
        expansion("enum Event { Unit, Tuple(String), Named { value: u8 } }")
            .unwrap()
            .is_empty()
    );
}

#[test]
fn supported_shapes_expand_to_parseable_inherent_impls() {
    for source in [
        "pub enum Event { #[variant(is, as_ref, try_into)] Unit, #[variant(is, as_ref, try_into)] One(String), #[variant(as_ref, try_into)] Many(u8, String), #[variant(as_ref, try_into)] Named { count: u8, text: String }, #[variant(as_ref, try_into)] EmptyTuple(), #[variant(as_ref, try_into)] EmptyNamed {} }",
        "pub(crate) enum Borrowed<'a, T: ?Sized, const N: usize> where T: 'a { #[variant(as_ref, try_into)] Value { item: &'a T, bytes: [u8; N] }, Other }",
        "enum Recursive<T> { #[variant(is, as_ref, try_into)] Node(T, Box<Self>), End }",
        "enum Associated<T: Source> { #[variant(as_ref, try_into)] Value(T::Item), None }",
        "enum Raw { #[variant(is, as_ref, try_into, name = r#match)] r#type { r#type: u8 } }",
        "#[repr(u8)] enum Code { #[variant(is)] HTTPError = 3, Other = 8 }",
    ] {
        syn::parse2::<syn::ItemImpl>(expansion(source).unwrap()).unwrap();
    }
}

#[test]
fn only_requested_operations_are_emitted() {
    let output = expansion(
        "enum Event { #[variant(is, name = ready)] Active(u8), #[variant(try_into)] Data(String), Hidden }",
    )
    .unwrap()
    .to_string();
    assert!(output.contains("fn is_ready"));
    assert!(output.contains("fn try_into_data"));
    assert!(!output.contains("fn as_ready"));
    assert!(!output.contains("fn try_into_ready"));
    assert!(!output.contains("fn is_hidden"));
}

#[test]
fn snake_names_preserve_acronyms_digits_and_existing_underscores() {
    for (source, expected) in [
        ("Ready", "ready"),
        ("HTTPError", "http_error"),
        ("HTTP2Frame", "http2_frame"),
        ("Version2", "version2"),
        ("V2HTTPResponse", "v2_http_response"),
        ("already_snake", "already_snake"),
        ("_1", "_1"),
        ("__HTTPError", "__http_error"),
        ("__", "__"),
        ("ÖtherValue", "öther_value"),
    ] {
        assert_eq!(snake_case(source), expected);
    }
}

#[test]
fn a_marker_must_select_operations_explicitly() {
    for source in [
        "enum Event { #[variant] Ready }",
        "enum Event { #[variant()] Ready }",
        "enum Event { #[variant(name = active)] Ready }",
    ] {
        assert!(expansion(source)
            .unwrap_err()
            .to_string()
            .contains("select at least one variant operation"));
    }
}

#[test]
fn malformed_duplicate_and_unknown_options_have_focused_errors() {
    for (source, message) in [
        (
            "enum Event { #[variant(as_mut)] Ready }",
            "unknown variant option",
        ),
        (
            "enum Event { #[variant(is, is)] Ready }",
            "duplicate variant operation `is`",
        ),
        (
            "enum Event { #[variant(as_ref, as_ref)] Ready }",
            "duplicate variant operation `as_ref`",
        ),
        (
            "enum Event { #[variant(try_into, try_into)] Ready }",
            "duplicate variant operation `try_into`",
        ),
        (
            "enum Event { #[variant(is, name = ready, name = active)] Ready }",
            "duplicate variant `name` option",
        ),
        (
            "enum Event { #[variant(is)] #[variant(as_ref)] Ready }",
            "use one #[variant(...)] attribute",
        ),
        (
            "enum Event { #[variant(is = true)] Ready }",
            "is a flag and takes no value",
        ),
        (
            "enum Event { #[variant(as_ref())] Ready }",
            "is a flag and takes no value",
        ),
        (
            "enum Event { #[variant = ready] Ready }",
            "expected #[variant(is, as_ref, try_into)]",
        ),
    ] {
        let error = expansion(source).unwrap_err().to_string();
        assert!(error.contains(message), "{source}: {error}");
    }
}

#[test]
fn misplaced_attributes_are_rejected_even_in_unselected_variants() {
    for (source, message) in [
        (
            "#[variant(is)] enum Event { Ready }",
            "not on the enum itself",
        ),
        (
            "enum Event { Ready(#[variant(as_ref)] String) }",
            "not on payload fields",
        ),
        (
            "enum Event { #[variant(as_ref)] Ready { #[variant(is)] value: u8 } }",
            "not on payload fields",
        ),
        ("struct Record { value: u8 }", "Variants supports enums"),
        ("struct Record(u8);", "Variants supports enums"),
        (
            "union Choice { byte: u8, short: u16 }",
            "Variants supports enums",
        ),
    ] {
        let error = expansion(source).unwrap_err().to_string();
        assert!(error.contains(message), "{source}: {error}");
    }
}

#[test]
fn converted_and_overridden_names_are_checked_for_collisions() {
    for source in [
        "enum Event { #[variant(as_ref)] HTTPError, #[variant(as_ref)] HttpError }",
        "enum Event { #[variant(is, name = ready)] Active, #[variant(is, name = r#ready)] Pending }",
        "enum Event { #[variant(try_into, name = record)] Data(u8), #[variant(try_into)] Record(String) }",
        "enum Event { #[variant(is)] HTTPError, #[variant(as_ref)] HttpError }",
    ] {
        assert!(expansion(source)
            .unwrap_err()
            .to_string()
            .contains("already used by another selected variant"));
    }
    // An explicit distinct stem resolves a default-name collision.
    expansion(
        "enum Event { #[variant(is)] HTTPError, #[variant(as_ref, name = alternate_http_error)] HttpError }",
    )
    .unwrap();
}

#[test]
fn remaining_conditional_attributes_are_rejected_only_when_selected() {
    expansion("enum Event { #[cfg(any())] Ignored(#[cfg(any())] u8), Ready }").unwrap();
    for source in [
        "enum Event { #[variant(is)] #[cfg(any())] Ready }",
        "enum Event { #[variant(as_ref)] Ready(#[cfg_attr(any(), allow(dead_code))] u8) }",
        "enum Event { #[variant(try_into)] Ready { #[cfg(any())] value: u8 } }",
    ] {
        assert!(expansion(source)
            .unwrap_err()
            .to_string()
            .contains("conditional attributes"));
    }
}

#[test]
fn single_variant_output_has_no_unreachable_fallback() {
    let output = expansion("enum Event { #[variant(is, as_ref, try_into)] Only(String) }")
        .unwrap()
        .to_string();
    assert!(!output.contains("=> false"));
    assert!(!output.contains("Option :: None"));
    assert!(!output.contains("Result :: Err"));
    let multiple = expansion("enum Event { #[variant(is, as_ref, try_into)] First(String), Last }")
        .unwrap()
        .to_string();
    assert!(multiple.contains("=> false"));
    assert!(multiple.contains("Option :: None"));
    assert!(multiple.contains("Result :: Err"));
}

#[test]
fn named_fields_use_fresh_explicit_bindings() {
    let output = expansion(
        "enum Event<const N: usize, const __ergonomics_variant_field0: usize> { #[variant(as_ref, try_into)] Data { N: [u8; N], original: usize }, Other }",
    )
    .unwrap()
    .to_string();
    assert!(output.contains("N : __ergonomics_variant_field0_1"));
    assert!(!output.contains("Data { N ,"));
}
