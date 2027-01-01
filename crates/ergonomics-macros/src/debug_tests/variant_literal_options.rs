use super::*;

#[test]
fn literal_requires_one_string_literal_and_one_variant_attribute() {
    for option in [
        "literal",
        "literal()",
        "literal(\"text\")",
        "literal = 1",
        "literal = marker",
        "literal = concat!(\"text\")",
        "literal = b\"text\"",
        "literal = ('x')",
        "literal = { \"text\" }",
    ] {
        assert!(
            error(&format!("enum E {{ #[debug({option})] Value }}"))
                .contains("Debug literal requires a string literal"),
            "{option}"
        );
    }
    assert!(
        error(r#"enum E { #[debug(literal = "a", literal = "b")] Value }"#)
            .contains("duplicate Debug literal option")
    );
    assert!(
        error(r#"enum E { #[debug(literal = "a")] #[debug(literal = "b")] Value }"#)
            .contains("use one #[debug(...)] attribute per variant")
    );
    for attribute in ["#[debug]", "#[debug = \"text\"]"] {
        assert!(error(&format!("enum E {{ {attribute} Value }}"))
            .contains("expected #[debug(literal = \"...\")] on an enum variant"));
    }
    assert!(error("enum E { #[debug()] Value }").contains("empty Debug variant policy"));
}

#[test]
fn other_variant_options_remain_invalid_even_beside_a_literal() {
    for option in [
        "explicit",
        "named",
        "display",
        "non_exhaustive",
        "show",
        "redact",
        "unquoted",
        "skip",
        "omit",
        "summary = callback",
        "bound()",
        "rename = \"name\"",
        "flatten(member)",
    ] {
        for options in [
            option.to_owned(),
            format!("literal = \"fixed\", {option}"),
            format!("{option}, literal = \"fixed\""),
        ] {
            assert!(
                error(&format!("enum E {{ #[debug({options})] Value }}"))
                    .contains("unknown Debug variant option"),
                "{options}"
            );
        }
    }
}

#[test]
fn literal_variants_reject_every_surviving_field_policy() {
    for attribute in [
        "#[debug]",
        "#[debug()]",
        "#[debug(show)]",
        "#[debug(redact, unquoted)]",
        "#[debug(skip)]",
        "#[debug(omit)]",
        "#[debug(rename = \"value\")]",
        "#[debug(summary = summarize, flatten(count))]",
        "#[debug(literal = \"value\")]",
    ] {
        for fields in [
            format!("({attribute} u8)"),
            format!("{{ {attribute} value: u8 }}"),
        ] {
            assert!(error(&format!(
                "enum E {{ #[debug(literal = \"fixed\")] Value {fields} }}"
            )).contains("Debug literal formats the whole variant; field #[debug(...)] policies are not allowed"));
        }
    }
    expansion(r#"enum E { #[debug(literal = "fixed")] Value(#[source] u8) }"#);
}

#[test]
fn literal_does_not_introduce_a_type_or_field_policy() {
    assert!(error(r#"#[debug(literal = "fixed")] struct E;"#).contains("unknown Debug type option"));
    assert!(error(r#"struct E(#[debug(literal = "fixed")] u8);"#)
        .contains("unknown Debug field option"));
    for declaration in [
        r#"struct E<#[debug(literal = "fixed")] T>(T);"#,
        r#"struct E<#[debug(literal = "fixed")] 'a>(&'a u8);"#,
        r#"struct E<#[debug(literal = "fixed")] const N: usize>([u8; N]);"#,
    ] {
        assert!(
            error(declaration).contains("Debug policies are not supported on generic parameters")
        );
    }
}

#[test]
fn whole_owner_display_rejects_every_variant_debug_attribute() {
    for attribute in [
        "#[debug]",
        "#[debug()]",
        "#[debug(show)]",
        "#[debug(literal = \"fixed\")]",
    ] {
        assert!(error(&format!("#[debug(display)] enum E {{ {attribute} Value(u8) }}"))
            .contains("Debug display forwards the whole value; variant #[debug(...)] policies are not allowed"));
    }
}

#[test]
fn layout_flags_require_an_applicable_native_shape() {
    for shape in [
        "Hidden",
        "Hidden()",
        "Hidden(u8)",
        "Hidden {}",
        "Hidden { value: u8 }",
    ] {
        for (flag, message) in [
            ("named", "Debug named requires at least one tuple shape"),
            (
                "non_exhaustive",
                "Debug non_exhaustive requires a named or tuple shape",
            ),
        ] {
            assert!(error(&format!(
                "#[debug({flag})] enum E {{ #[debug(literal = \"fixed\")] {shape}, Unit }}"
            ))
            .contains(message));
        }
    }
    expansion(r#"#[debug(named)] enum E { #[debug(literal = "fixed")] Hidden(u8), Native() }"#);
    expansion(
        r#"#[debug(non_exhaustive)] enum E { #[debug(literal = "fixed")] Hidden(u8), Native {} }"#,
    );
}

#[test]
fn remaining_conditional_attributes_cannot_hide_unvalidated_literal_inputs() {
    for declaration in [
        r#"enum E { #[cfg(any())] #[debug(literal = "fixed")] Value(u8) }"#,
        r#"enum E { #[debug(literal = "fixed")] Value(#[cfg(any())] u8) }"#,
        r#"enum E { #[debug(literal = "fixed")] Value(#[cfg_attr(any(), debug(show))] u8) }"#,
    ] {
        assert!(error(declaration).contains("remaining conditional attributes"));
    }
}
