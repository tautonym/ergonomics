use super::*;

#[test]
fn rename_is_a_modifier_and_explicit_mode_still_requires_a_policy() {
    for policy in [
        "rename = \"count\"",
        "show, rename = \"count\"",
        "rename = \"count\", redact",
        "summary = summarize, rename = \"count\"",
    ] {
        expansion(&format!("struct C {{ #[debug({policy})] value: u8 }}"));
    }
    assert!(
        error("#[debug(explicit)] struct C { #[debug(rename = \"count\")] value: u8 }")
            .contains("Debug explicit mode requires")
    );
    expansion("#[debug(explicit)] struct C { #[debug(rename = \"count\", show)] value: u8 }");
}

#[test]
fn rename_requires_one_literal_and_a_named_visible_output() {
    for policy in [
        "rename",
        "rename(name)",
        "rename = name",
        "rename = 3",
        "rename = concat!(\"name\")",
    ] {
        assert!(
            error(&format!("struct C {{ #[debug({policy})] value: u8 }}"))
                .contains("Debug rename requires a string literal")
        );
    }
    assert!(
        error("struct C { #[debug(rename = \"a\", rename = \"b\")] value: u8 }")
            .contains("duplicate Debug rename option")
    );
    for declaration in [
        "struct C(#[debug(rename = \"value\")] u8);",
        "struct C { #[debug(skip, rename = \"value\")] hidden: u8 }",
        "enum C { Value(#[debug(show, rename = \"value\")] u8) }",
    ] {
        assert!(error(declaration).contains("Debug rename requires a named output field"));
    }
}

#[test]
fn non_exhaustive_is_a_unique_container_flag_with_an_effect() {
    for (option, message) in [
        ("non_exhaustive = true", "non_exhaustive is a flag"),
        ("non_exhaustive()", "non_exhaustive is a flag"),
        (
            "non_exhaustive, non_exhaustive",
            "duplicate Debug non_exhaustive option",
        ),
    ] {
        assert!(error(&format!("#[debug({option})] struct C {{}}")).contains(message));
    }
    for declaration in ["struct C;", "enum C {}", "enum C { A, B }"] {
        assert!(error(&format!("#[debug(non_exhaustive)] {declaration}"))
            .contains("Debug non_exhaustive requires a named or tuple shape"));
    }
    for declaration in ["struct C {}", "struct C();", "enum C { A, B(), C {} }"] {
        expansion(&format!("#[debug(non_exhaustive)] {declaration}"));
    }
    assert!(error("struct C { #[debug(non_exhaustive)] value: u8 }")
        .contains("unknown Debug field option"));
}

#[test]
fn flatten_requires_one_nonempty_list_of_named_members() {
    for policy in [
        "flatten",
        "flatten = name",
        "flatten()",
        "flatten(0)",
        "flatten(name.value)",
        "flatten(name = other)",
        "flatten(\"name\")",
        "flatten(name())",
    ] {
        assert!(
            error(&format!(
                "struct C {{ #[debug(summary = summarize, {policy})] value: u8 }}"
            ))
            .contains("Debug flatten requires a nonempty list of named members"),
            "{policy}"
        );
    }
    assert!(
        error("struct C { #[debug(summary = summarize, flatten(a), flatten(b))] value: u8 }")
            .contains("duplicate Debug flatten option")
    );
    for members in ["name, name", "name, r#name", "r#type, r#type"] {
        assert!(error(&format!(
            "struct C {{ #[debug(summary = summarize, flatten({members}))] value: u8 }}"
        ))
        .contains("duplicate Debug flattened member"));
    }
}

#[test]
fn flatten_requires_a_summary_with_named_output() {
    for policy in [
        "flatten(name)",
        "show, flatten(name)",
        "redact, flatten(name)",
        "skip, flatten(name)",
    ] {
        assert!(
            error(&format!("struct C {{ #[debug({policy})] value: u8 }}"))
                .contains("Debug flatten requires summary = path")
        );
    }
    assert!(error(
        "struct C { #[debug(summary = summarize, flatten(name), rename = \"x\")] value: u8 }"
    )
    .contains("Debug flatten cannot be combined with rename"));
    for declaration in [
        "struct C(#[debug(summary = summarize, flatten(name))] u8);",
        "enum C { Value(#[debug(summary = summarize, flatten(name))] u8) }",
    ] {
        expansion(declaration);
    }
    expansion(
        "#[debug(explicit)] struct C { #[debug(flatten(name,), summary = summarize)] value: u8 }",
    );
}

#[test]
fn final_labels_must_be_unique_within_each_named_shape() {
    for fields in [
        "#[debug(rename = \"second\")] first: u8, second: u8",
        "#[debug(rename = \"same\")] first: u8, #[debug(redact, rename = \"same\")] second: u8",
        "#[debug(summary = summarize, flatten(name))] first: u8, name: u8",
        "#[debug(summary = summarize, flatten(name))] first: u8, #[debug(summary = summarize, flatten(name))] second: u8",
        "#[debug(summary = summarize, flatten(r#type))] first: u8, r#type: u8",
        "#[debug(rename = \"type\")] first: u8, r#type: u8",
    ] {
        for declaration in [format!("struct C {{ {fields} }}"), format!("enum C {{ Value {{ {fields} }} }}")] {
            assert!(error(&declaration).contains("duplicate Debug output label"), "{declaration}");
        }
    }
    expansion("enum C { First { #[debug(rename = \"name\")] a: u8 }, Second { #[debug(summary = summarize, flatten(name))] b: u8 } }");
    expansion("struct C { #[debug(skip)] name: u8, #[debug(summary = summarize, flatten(name))] value: u8 }");
}

#[test]
fn new_options_do_not_loosen_attribute_locations_or_callback_validation() {
    for declaration in [
        "#[debug(rename = \"x\")] struct C;",
        "#[debug(flatten(x))] struct C;",
    ] {
        assert!(error(declaration).contains("unknown Debug type option"));
    }
    for declaration in [
        "enum C { #[debug(non_exhaustive)] Value { field: u8 } }",
        "enum C { #[debug(rename = \"x\")] Value }",
    ] {
        assert!(error(declaration).contains("unknown Debug variant option"));
    }
    assert!(error("struct C<#[debug(flatten(x))] T>(T);")
        .contains("Debug policies are not supported on generic parameters"));
    assert!(error(
        "struct C { #[debug(summary = summarize::<type_macro!()>, flatten(name))] value: u8 }"
    )
    .contains("opaque macro input"));
}
