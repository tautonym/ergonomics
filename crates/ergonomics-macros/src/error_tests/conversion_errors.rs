use super::error;

#[test]
fn malformed_and_unknown_from_syntax_retains_the_existing_diagnostic_prefix() {
    for attribute in [
        "#[from()]",
        "#[from = true]",
        "#[from(into)]",
        "#[from(source)]",
        "#[from(skip)]",
        "#[from(other::no_source)]",
        "#[from[no_source]]",
        "#[from{no_source}]",
    ] {
        let input = format!("#[error(\"rejected\")] struct Failure({attribute} Cause);");
        assert!(
            error(&input).contains("expected #[from] without arguments or #[from(no_source)]"),
            "{attribute}"
        );
    }
}

#[test]
fn conversion_only_flag_rejects_duplicate_selections() {
    for options in ["no_source, no_source", "no_source, no_source,"] {
        let input = format!("#[error(\"rejected\")] struct Failure(#[from({options})] Cause);");
        assert!(error(&input).contains("duplicate from `no_source` option"));
    }
}

#[test]
fn conversion_only_flag_rejects_values_and_nested_arguments() {
    for option in [
        "no_source = true",
        "no_source = false",
        "no_source = \"false\"",
        "no_source()",
        "no_source(false)",
    ] {
        let input = format!("#[error(\"rejected\")] struct Failure(#[from({option})] Cause);");
        assert!(error(&input).contains("`no_source` is a flag and takes no value"));
    }
}

#[test]
fn conversion_only_flag_conflicts_with_explicit_sources_in_either_order() {
    for source in ["#[source]", "#[source(deref)]"] {
        for annotations in [
            format!("{source} #[from(no_source)]"),
            format!("#[from(no_source)] {source}"),
        ] {
            for input in [
                format!("#[error(\"rejected\")] struct Failure({annotations} Cause);"),
                format!("enum Failure {{ #[error(\"rejected\")] Input {{ {annotations} value: Cause }} }}"),
            ] {
                assert!(error(&input).contains(
                    "#[from(no_source)] cannot be combined with #[source] or #[source(deref)]"
                ));
            }
        }
    }
}

#[test]
fn conversion_only_flag_cannot_override_transparent_source_forwarding() {
    for input in [
        "#[error(transparent)] struct Failure(#[from(no_source)] Cause);",
        "#[error(transparent)] struct Failure { #[from(no_source)] value: Cause }",
        "enum Failure { #[error(transparent)] Input(#[from(no_source)] Cause) }",
        "enum Failure { #[error(transparent)] Input { #[from(no_source)] value: Cause } }",
    ] {
        assert!(error(input)
            .contains("#[from(no_source)] cannot be combined with #[error(transparent)]"));
    }
}

#[test]
fn conversion_only_flag_keeps_the_single_payload_field_requirement() {
    for input in [
        "#[error(\"rejected\")] struct Failure(#[from(no_source)] Cause, u8);",
        "#[error(\"rejected\")] struct Failure { #[from(no_source)] value: Cause, context: u8 }",
        "enum Failure { #[error(\"rejected\")] Input(#[from(no_source)] Cause, u8) }",
        "enum Failure { #[error(\"rejected\")] Input { #[from(no_source)] value: Cause, context: u8 } }",
    ] {
        assert!(error(input).contains("#[from] requires exactly one field"));
    }
}

#[test]
fn one_from_attribute_is_required_regardless_of_source_policy() {
    for annotations in [
        "#[from] #[from(no_source)]",
        "#[from(no_source)] #[from]",
        "#[from(no_source)] #[from(no_source)]",
    ] {
        let input = format!("#[error(\"rejected\")] struct Failure({annotations} Cause);");
        assert!(error(&input).contains("use one #[from] attribute per field"));
    }
}

#[test]
fn conversion_only_selection_stays_on_fields_not_owners_variants_or_generics() {
    for input in [
        "#[from(no_source)] #[error(\"rejected\")] struct Failure;",
        "enum Failure { #[from(no_source)] #[error(\"rejected\")] Input(Cause) }",
        "#[error(\"rejected\")] struct Failure<#[from(no_source)] T>(T);",
        "#[error(\"rejected\")] struct Failure<#[from(no_source)] 'a>(&'a str);",
        "#[error(\"rejected\")] struct Failure<#[from(no_source)] const N: usize>([u8; N]);",
    ] {
        assert!(error(input).contains("individual error fields"));
    }
}

#[test]
fn duplicate_conversion_types_are_rejected_across_source_policies() {
    for (first, second) in [
        ("#[from]", "#[from(no_source)]"),
        ("#[from(no_source)]", "#[from]"),
        ("#[from(no_source)]", "#[from(no_source)]"),
    ] {
        let input = format!(
            "enum Failure {{ #[error(\"first\")] First({first} Cause), #[error(\"second\")] Second({second} Cause) }}"
        );
        assert!(error(&input).contains("duplicate #[from] source type"));
    }
}

#[test]
fn conversion_only_does_not_hide_invalid_source_annotations() {
    for annotation in ["#[source(unknown)]", "#[source(deref = true)]"] {
        let input = format!(
            "#[error(\"rejected\")] struct Failure(#[from(no_source)] {annotation} Cause);"
        );
        let diagnostic = error(&input);
        assert!(
            diagnostic.contains("unknown source option")
                || diagnostic.contains("source `deref` does not take a value")
        );
    }
}
