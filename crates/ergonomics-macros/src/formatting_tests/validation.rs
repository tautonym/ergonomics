use super::*;

#[test]
fn unsupported_captures_have_focused_diagnostics() {
    for (source, expected) in [
        (
            "#[display(\"{}\")] struct Value(u8);",
            "implicit format captures",
        ),
        (
            "#[display(\"{missing}\")] struct Value { present: u8 }",
            "unknown field `missing`",
        ),
        ("#[display(\"{2}\")] struct Value(u8);", "tuple index 2"),
        (
            "#[display(\"{0}\")] struct Value { present: u8 }",
            "numeric format captures require tuple fields",
        ),
        (
            "#[display(\"{0:width$}\")] struct Value(u8);",
            "dynamic width and precision",
        ),
        (
            "#[display(\"{0:.*}\")] struct Value(u8);",
            "dynamic width and precision",
        ),
        (
            "#[display(\"{value.len()}\")] struct Value { value: String }",
            "expressions are not supported",
        ),
        (
            "#[display(\"{r#type}\")] struct Value { r#type: u8 }",
            "unraw field name",
        ),
        ("#[display(\"{\")] struct Value;", "unclosed `{`"),
        ("#[display(\"}\")] struct Value;", "unmatched `}`"),
        (
            "#[display(\"{0:{1}}\")] struct Value(u8, u8);",
            "nested braces",
        ),
    ] {
        assert!(
            expansion(source)
                .unwrap_err()
                .to_string()
                .contains(expected),
            "{source}"
        );
    }
}

#[test]
fn missing_duplicate_misplaced_and_malformed_annotations_are_rejected() {
    for (source, expected) in [
        ("struct Value;", "to this struct"),
        ("enum Value { Missing }", "to this variant"),
        ("#[display(\"all\")] enum Value {}", "on every enum variant"),
        (
            "#[display(\"a\")] #[display(\"b\")] struct Value;",
            "use one #[display(...)]",
        ),
        (
            "#[display(\"x\")] struct Value { #[display(\"x\")] value: u8 }",
            "not on a field",
        ),
        (
            "#[display(\"x\")] struct Value<#[display(\"x\")] T>(T);",
            "not on a generic parameter",
        ),
        ("#[display] struct Value;", "expected attribute arguments"),
        ("#[display()] struct Value;", "expected a format string"),
        ("#[display(12)] struct Value;", "expected a format string"),
        (
            "#[display(debug)] struct Value;",
            "expected a format string",
        ),
        (
            "#[display(\"{}\", 0)] struct Value;",
            "expressions are not supported",
        ),
        (
            "#[display(transparent)] struct Value;",
            "requires exactly one field",
        ),
        (
            "enum Value { #[display(transparent)] Pair(u8, u8) }",
            "requires exactly one field",
        ),
        ("union Value { value: u8 }", "not unions"),
    ] {
        assert!(
            expansion(source)
                .unwrap_err()
                .to_string()
                .contains(expected),
            "{source}"
        );
    }
}

#[test]
fn packed_and_remaining_conditional_shapes_are_rejected() {
    for (source, expected) in [
        (
            "#[repr(packed)] #[display(\"{0}\")] struct Value(u32);",
            "#[repr(packed)]",
        ),
        (
            "#[repr(C, packed(2))] #[display(\"{0}\")] struct Value(u32);",
            "#[repr(packed)]",
        ),
        (
            "#[display(\"{0}\")] struct Value(#[cfg(test)] u8);",
            "conditional attributes on fields",
        ),
        (
            "enum Value { #[cfg(test)] #[display(\"unit\")] Unit }",
            "conditional attributes on variants",
        ),
        (
            "enum Value { #[display(\"{0}\")] Tuple(#[cfg_attr(test, allow(dead_code))] u8) }",
            "conditional attributes on fields",
        ),
    ] {
        assert!(
            expansion(source)
                .unwrap_err()
                .to_string()
                .contains(expected),
            "{source}"
        );
    }
}
