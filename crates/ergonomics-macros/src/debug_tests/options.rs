use super::*;

#[test]
fn explicit_mode_requires_a_policy_for_each_payload_field() {
    for declaration in [
        "#[debug(explicit)] struct Config { endpoint: String }",
        "#[debug(explicit)] struct Secret<T>(T);",
        "#[debug(explicit)] enum Config { Ready, Active { endpoint: String } }",
        "#[debug(explicit)] enum Config { Ready, Active(String) }",
    ] {
        assert!(error(declaration).contains("Debug explicit mode requires"));
    }
    expansion("#[debug(explicit)] struct Unit;");
    expansion("#[debug(explicit)] enum Empty {}");
    expansion("#[debug(explicit)] enum Units { A, B(), C {} }");
}

#[test]
fn field_policies_are_exclusive() {
    for policy in [
        "show, redact",
        "redact, show",
        "show, show",
        "redact, redact",
    ] {
        assert!(
            error(&format!("struct C {{ #[debug({policy})] value: u8 }}"))
                .contains("select exactly one Debug field policy")
        );
    }
    assert!(
        error("struct C { #[debug(show)] #[debug(redact)] value: u8 }")
            .contains("use one #[debug(...)] attribute per field")
    );
}

#[test]
fn field_policy_errors_are_focused() {
    for (policy, diagnostic) in [
        ("omit()", "omit is a flag"),
        ("omit = true", "omit is a flag"),
        ("bound()", "unknown Debug field option"),
        ("explicit", "unknown Debug field option"),
        ("show = true", "show is a flag"),
        ("show()", "show is a flag"),
        ("redact()", "use #[debug(redact)]"),
        (
            "redact = 7",
            "Debug redaction marker must be a string literal",
        ),
        (
            "redact = marker",
            "Debug redaction marker must be a string literal",
        ),
        (
            "redact = concat!(\"fixed\")",
            "Debug redaction marker must be a string literal",
        ),
        ("", "empty Debug field policy"),
    ] {
        assert!(
            error(&format!("struct C {{ #[debug({policy})] value: u8 }}")).contains(diagnostic),
            "{policy}"
        );
    }
    assert!(error("struct C { #[debug] value: u8 }").contains("expected #[debug(show)]"));
}

#[test]
fn container_options_and_locations_are_checked() {
    for (policy, diagnostic) in [
        ("", "empty #[debug(...)] type attribute"),
        ("show", "unknown Debug type option"),
        ("redact", "unknown Debug type option"),
        ("explicit = true", "explicit is a flag"),
        ("explicit()", "explicit is a flag"),
        ("explicit, explicit", "duplicate Debug explicit option"),
        ("bound(), bound()", "duplicate Debug bound option"),
        ("bound = \"T: Debug\"", "expected bound(predicate, ...)"),
    ] {
        assert!(
            error(&format!("#[debug({policy})] struct C;")).contains(diagnostic),
            "{policy}"
        );
    }
    assert!(error("#[debug] struct C;").contains("expected #[debug(explicit)]"));
    assert!(error("#[debug(explicit)] #[debug(bound())] struct C;")
        .contains("use one #[debug(...)] attribute per type"));
    assert!(error("enum C { #[debug(redact)] Value(u8) }").contains("unknown Debug variant option"));
    for declaration in [
        "struct C<#[debug(bound())] T>(T);",
        "struct C<#[debug(show)] 'a>(&'a u8);",
        "struct C<#[debug(show)] const N: usize>([u8; N]);",
    ] {
        assert!(
            error(declaration).contains("Debug policies are not supported on generic parameters")
        );
    }
}

#[test]
fn unsupported_layouts_and_conditional_shapes_are_rejected() {
    assert!(error("union C { value: u8 }").contains("not unions"));
    for representation in ["packed", "C, packed(2)"] {
        assert!(error(&format!(
            "#[repr({representation})] struct C {{ value: u8 }}"
        ))
        .contains("does not support #[repr(packed)]"));
    }
    for declaration in [
        "struct C { #[cfg(unix)] value: u8 }",
        "enum C { #[cfg(unix)] Value }",
        "enum C { Value(#[cfg_attr(unix, doc = \"field\")] u8) }",
        "struct C<#[cfg(unix)] T>(T);",
    ] {
        assert!(error(declaration).contains("remaining conditional attributes"));
    }
}

#[test]
fn marker_literals_are_data() {
    let implementation =
        expansion(r###"struct C { #[debug(redact = r#"{value}\n"#)] value: String }"###);
    assert!(body(&implementation).contains("{value}"));
    assert!(!body(&implementation).contains("self . value"));
}
