use super::*;

#[test]
fn unquoted_redaction_uses_fixed_literal_without_payload_access_or_bounds() {
    for field in [
        "#[debug(redact, unquoted)] T",
        "#[debug(unquoted, redact)] T",
    ] {
        let implementation = expansion(&format!("struct Secret<T: ?Sized>({field});"));
        let emitted = body(&implementation);
        assert!(emitted.contains("write_str (\"[redacted]\")"));
        assert!(emitted.contains("struct __ErgonomicsDebugRedaction0"));
        assert!(emitted.contains(":: core :: fmt :: Debug for __ErgonomicsDebugRedaction0"));
        assert!(!emitted.contains("self . 0"));
        assert!(predicates(&implementation).is_empty());
        for forbidden in [
            ":: std",
            ":: alloc",
            "allow",
            "format !",
            "format_args",
            "clone",
        ] {
            assert!(!emitted.contains(forbidden), "{forbidden}");
        }
    }
}

#[test]
fn unquoted_marker_is_unchanged_literal_data_and_can_be_renamed() {
    let marker = "{credential}\n\"hidden\"\\path";
    let implementation = expansion(&format!(
        "#[debug(explicit)] struct Config<T> {{ #[debug(redact = {marker:?}, unquoted, rename = \"credential\")] secret: T }}"
    ));
    let emitted = body(&implementation);
    let literal = syn::LitStr::new(marker, Span::call_site());
    assert!(emitted.contains(&quote!(write_str(#literal)).to_string()));
    assert!(emitted.contains("field (\"credential\""));
    assert!(!emitted.contains("self . secret"));
    assert!(predicates(&implementation).is_empty());
    assert!(!emitted.contains("finish_non_exhaustive"));
}

#[test]
fn unquoted_enum_redaction_keeps_wildcards_and_native_shapes() {
    let implementation = expansion(
        "enum Event<T> { Named { #[debug(redact = \"<hidden>\", unquoted)] value: T }, Tuple(#[debug(redact, unquoted)] T), Unit }",
    );
    let emitted = body(&implementation);
    assert!(emitted.contains("value : _"));
    assert!(emitted.contains("Self :: Tuple (_ ,)"));
    assert!(!emitted.contains("ref "));
    assert!(emitted.contains("debug_struct (\"Named\")"));
    assert!(emitted.contains("debug_tuple (\"Tuple\")"));
    assert!(emitted.contains("write_str (\"Unit\")"));
    assert_eq!(
        emitted.matches("struct __ErgonomicsDebugRedaction").count(),
        2
    );
    assert!(predicates(&implementation).is_empty());
}

#[test]
fn quoted_redaction_keeps_its_existing_emission_and_bounds() {
    let implementation = expansion(
        "struct Config<T> { #[debug(redact)] default: T, #[debug(redact = \"[private]\")] custom: T, visible: u8 }",
    );
    let emitted = body(&implementation);
    assert!(emitted.contains("field (\"default\" , & \"[redacted]\")"));
    assert!(emitted.contains("field (\"custom\" , & \"[private]\")"));
    assert!(!emitted.contains("__ErgonomicsDebugRedaction"));
    assert_eq!(
        predicates(&implementation),
        ["u8 : :: core :: fmt :: Debug"]
    );
}

#[test]
fn unquoted_modifier_requires_redaction_and_does_not_enable_flattening() {
    for policy in ["", "show, ", "skip, ", "omit, ", "summary = view, "] {
        assert!(error(&format!(
            "struct C {{ #[debug({policy}unquoted)] value: u8 }}"
        ))
        .contains("Debug unquoted requires redact"));
    }
    assert!(
        error("struct C { #[debug(redact, unquoted, flatten(value))] value: u8 }")
            .contains("Debug flatten requires summary = path")
    );
    assert!(error("#[debug(unquoted)] struct C;").contains("unknown Debug type option"));
    assert!(error("enum C { #[debug(unquoted)] Value }").contains("unknown Debug variant option"));
}

#[test]
fn unquoted_is_a_unique_flag_and_redaction_remains_literal_only() {
    for option in ["unquoted = true", "unquoted()", "unquoted(value)"] {
        assert!(error(&format!(
            "struct C {{ #[debug(redact, {option})] value: u8 }}"
        ))
        .contains("unquoted is a flag"));
    }
    assert!(
        error("struct C { #[debug(redact, unquoted, unquoted)] value: u8 }")
            .contains("duplicate Debug unquoted option")
    );
    for marker in ["MARKER", "marker()", "5", "b\"hidden\""] {
        assert!(error(&format!(
            "struct C {{ #[debug(redact = {marker}, unquoted)] value: u8 }}"
        ))
        .contains("Debug redaction marker must be a string literal"));
    }
}

#[test]
fn unquoted_helpers_are_hygienic_and_authored_bounds_still_apply() {
    let implementation = expansion(
        "#[debug(bound(T: Marker))] struct C<T, __ErgonomicsDebugRedaction0> { #[debug(redact, unquoted)] value: T, #[debug(omit)] __ergonomics_debug_redaction_formatter0: __ErgonomicsDebugRedaction0 }",
    );
    let emitted = body(&implementation);
    assert!(emitted.contains("struct __ErgonomicsDebugRedaction1"));
    assert!(emitted.contains("__ergonomics_debug_redaction_formatter1 : & mut"));
    assert_eq!(predicates(&implementation), ["T : Marker"]);
}
