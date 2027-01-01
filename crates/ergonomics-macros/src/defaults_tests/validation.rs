use super::*;

#[test]
fn enums_require_an_explicit_default_variant_including_empty_enums() {
    for source in ["enum Empty {}", "enum Mode { First, Second }"] {
        assert!(error(source).contains("requires exactly one #[default] variant"));
    }
}

#[test]
fn multiple_default_variants_or_repeated_markers_are_diagnosed() {
    assert!(error("enum Choice { #[default] First, #[default] Second }")
        .contains("select exactly one #[default] enum variant"));
    assert!(error("enum Choice { #[default] #[default] First }")
        .contains("use one #[default] attribute on an enum variant"));
}

#[test]
fn variant_selection_requires_a_bare_marker() {
    for source in [
        "enum Choice { #[default()] First }",
        "enum Choice { #[default(4)] First }",
        "enum Choice { #[default = 4] First }",
        "enum Choice { #[default(bound())] First }",
    ] {
        assert!(error(source).contains("select an enum variant with bare #[default]"));
    }
}

#[test]
fn unselected_fields_cannot_carry_ignored_initializers() {
    for source in [
        "enum Choice { #[default] First, Other(#[default(4)] u8) }",
        "enum Choice { Other { #[default] value: u8 }, #[default] First }",
    ] {
        assert!(error(source)
            .contains("only supported on fields of the selected #[default] enum variant"));
    }
}

#[test]
fn malformed_and_repeated_field_initializers_are_diagnosed() {
    for (source, expected) in [
        (
            "struct Value(#[default] u8);",
            "expected #[default(expression)] on a field",
        ),
        (
            "struct Value(#[default = 3] u8);",
            "expected #[default(expression)] on a field",
        ),
        (
            "struct Value(#[default()] u8);",
            "empty #[default(...)] field attribute",
        ),
        (
            "struct Value(#[default(1, 2)] u8);",
            "expected one default expression",
        ),
        (
            "struct Value(#[default(1,,)] u8);",
            "expected one default expression",
        ),
        (
            "struct Value(#[default(1)] #[default(2)] u8);",
            "use one #[default(expression)] attribute per field",
        ),
    ] {
        assert!(error(source).contains(expected), "{source}");
    }
}

#[test]
fn malformed_unknown_and_duplicate_type_options_are_diagnosed() {
    for (source, expected) in [
        (
            "#[default] struct Value;",
            "expected #[default(bound(...))]",
        ),
        (
            "#[default = 3] struct Value;",
            "expected #[default(bound(...))]",
        ),
        (
            "#[default()] struct Value;",
            "empty #[default(...)] type attribute",
        ),
        ("#[default(other)] struct Value;", "unknown default option"),
        (
            "#[default(bound = \"T: Default\")] struct Value<T>(T);",
            "expected bound(predicate, ...)",
        ),
        (
            "#[default(bound(), bound())] struct Value;",
            "duplicate default bound option",
        ),
        (
            "#[default(bound())] #[default(bound())] struct Value;",
            "use one #[default(...)] attribute per type",
        ),
    ] {
        assert!(error(source).contains(expected), "{source}");
    }
}

#[test]
fn invalid_predicate_syntax_is_not_parsed_as_a_string_policy() {
    for source in [
        "#[default(bound(\"T: Default\"))] struct Value<T>(T);",
        "#[default(bound(T: =>))] struct Value<T>(T);",
        "#[default(bound(T: Default), other)] struct Value<T>(T);",
    ] {
        assert!(expand(syn::parse_str(source).unwrap()).is_err(), "{source}");
    }
}

#[test]
fn helper_attributes_do_not_belong_on_generic_parameters() {
    for source in [
        "struct Value<#[default] T>(T);",
        "struct Value<#[default] 'a>(&'a str);",
        "struct Value<#[default] const N: usize>([u8; N]);",
    ] {
        assert!(error(source).contains("not supported on generic parameters"));
    }
}

#[test]
fn remaining_conditional_shapes_are_rejected_even_on_unselected_payloads() {
    for source in [
        "struct Value<#[cfg(flag)] T>(T);",
        "struct Value { #[cfg(flag)] value: u8 }",
        "struct Value(#[cfg_attr(flag, doc = \"conditional\")] u8);",
        "enum Choice { #[cfg(flag)] #[default] First, Other }",
        "enum Choice { #[default] First, Other(#[cfg(flag)] u8) }",
    ] {
        assert!(error(source).contains("remaining conditional attributes"));
    }
}

#[test]
fn unions_and_packed_representations_are_rejected() {
    assert!(error("union Value { byte: u8, word: u32 }").contains("structs and enums, not unions"));
    for source in [
        "#[repr(packed)] struct Value(u32);",
        "#[repr(C, packed(2))] struct Value { value: u32 }",
    ] {
        assert!(error(source).contains("does not support #[repr(packed)]"));
    }
}

#[test]
fn selected_non_exhaustive_variants_and_opaque_discriminants_are_not_replayed() {
    let implementation = expansion(
        "#[repr(u8)] enum Mode { #[default] #[non_exhaustive] Selected(#[default(make!(Self))] u8) = code!(), Other = next_code!() }",
    );
    let output = implementation.to_token_stream().to_string();
    assert!(output.contains("Self :: Selected (make ! (Self)"));
    assert!(!output.contains("code !"));
    assert!(!output.contains("next_code"));
    assert!(!output.contains("non_exhaustive"));
}
