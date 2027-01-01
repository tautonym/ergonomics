use super::*;

#[test]
fn omit_is_an_explicit_policy_without_access_labels_or_bounds() {
    for explicit in ["", "#[debug(explicit)]"] {
        let implementation = expansion(&format!(
            "{explicit} struct C<T> {{ #[debug(omit)] value: T }}"
        ));
        let emitted = body(&implementation);
        assert!(!emitted.contains("value"));
        assert!(!emitted.contains(". field ("));
        assert!(!emitted.contains("finish_non_exhaustive"));
        assert!(emitted.contains(". finish ()"));
        assert!(predicates(&implementation).is_empty());
    }
    expansion("struct C { #[debug(omit)] value: u8 }");
}

#[test]
fn omit_and_skip_are_exclusive_with_each_other_and_all_disclosure_policies() {
    for policy in [
        "omit, omit",
        "omit, skip",
        "skip, omit",
        "omit, show",
        "show, omit",
        "omit, redact",
        "redact, omit",
        "omit, summary = summarize",
        "summary = summarize, omit",
    ] {
        assert!(
            error(&format!("struct C {{ #[debug({policy})] value: u8 }}"))
                .contains("select exactly one Debug field policy")
        );
    }
}

#[test]
fn omitted_fields_cannot_have_output_modifiers() {
    for options in ["omit, rename = \"x\"", "rename = \"x\", omit"] {
        assert!(
            error(&format!("struct C {{ #[debug({options})] value: u8 }}"))
                .contains("Debug rename requires a named output field")
        );
    }
    for options in ["omit, flatten(name)", "flatten(name), omit"] {
        assert!(
            error(&format!("struct C {{ #[debug({options})] value: u8 }}"))
                .contains("Debug flatten requires summary = path")
        );
    }
    assert!(error("#[debug(omit)] struct C;").contains("unknown Debug type option"));
    assert!(error("enum C { #[debug(omit)] Value }").contains("unknown Debug variant option"));
}

#[test]
fn omitted_tuple_members_preserve_other_indices_and_bounds() {
    let implementation = expansion("struct C<T>(#[debug(omit)] T, u8, #[debug(omit)] T, bool);");
    let emitted = body(&implementation);
    assert!(!emitted.contains("self . 0"));
    assert!(emitted.contains("self . 1"));
    assert!(!emitted.contains("self . 2"));
    assert!(emitted.contains("self . 3"));
    assert_eq!(emitted.matches(". field (").count(), 2);
    assert!(!emitted.contains("finish_non_exhaustive"));
    assert_eq!(
        predicates(&implementation),
        [
            "u8 : :: core :: fmt :: Debug",
            "bool : :: core :: fmt :: Debug"
        ]
    );
}

#[test]
fn omitted_enum_payloads_are_unbound_in_each_shape() {
    let implementation = expansion(
        "enum C<T> { Named { #[debug(omit)] secret: T }, Tuple(#[debug(omit)] T), Unit }",
    );
    let emitted = body(&implementation);
    assert!(emitted.contains("secret : _"));
    assert!(emitted.contains("Self :: Tuple (_ ,)"));
    assert!(!emitted.contains("ref "));
    assert!(!emitted.contains(". field ("));
    assert!(!emitted.contains("finish_non_exhaustive"));
    assert_eq!(emitted.matches(". finish ()").count(), 2);
    assert!(predicates(&implementation).is_empty());
}

#[test]
fn explicit_non_exhaustive_and_skip_keep_their_markers_with_omit() {
    for declaration in [
        "#[debug(non_exhaustive)] struct C<T> { #[debug(omit)] hidden: T }",
        "#[debug(non_exhaustive)] struct C<T>(#[debug(omit)] T);",
        "struct C<T> { #[debug(omit)] hidden: T, #[debug(skip)] skipped: T }",
        "struct C<T>(#[debug(omit)] T, #[debug(skip)] T);",
        "enum C<T> { Value(#[debug(omit)] T, #[debug(skip)] T) }",
    ] {
        let emitted = body(&expansion(declaration));
        assert!(
            emitted.contains("finish_non_exhaustive ()"),
            "{declaration}"
        );
        assert!(!emitted.contains(". finish ()"), "{declaration}");
        assert!(!emitted.contains(". field ("), "{declaration}");
    }
}

#[test]
fn omitted_names_do_not_reserve_output_labels() {
    for declaration in [
        "struct C { #[debug(omit)] name: u8, #[debug(rename = \"name\")] visible: u8 }",
        "struct C { #[debug(omit)] name: u8, #[debug(summary = summarize, flatten(name))] source: u8 }",
        "enum C { Value { #[debug(omit)] name: u8, #[debug(rename = \"name\")] visible: u8 } }",
    ] {
        expansion(declaration);
    }
}

#[test]
fn omission_does_not_erase_authored_bounds_or_the_derive_marker() {
    let implementation = expansion("#[debug(bound(T: Marker))] struct C<T>(#[debug(omit)] T);");
    assert_eq!(predicates(&implementation), ["T : Marker"]);
    assert!(implementation
        .attrs
        .iter()
        .any(|attribute| attribute.path().is_ident("automatically_derived")));
}
