use super::*;

#[test]
fn literal_variants_use_only_wildcards_and_the_original_formatter() {
    let implementation = expansion(
        r#"enum Event<T> {
            #[debug(literal = "unit")] Unit,
            #[debug(literal = "empty tuple")] EmptyTuple(),
            #[debug(literal = "tuple")] Tuple(T, T),
            #[debug(literal = "empty record")] EmptyRecord {},
            #[debug(literal = "record")] Record { first: T, second: T },
        }"#,
    );
    let emitted = body(&implementation);
    for (pattern, literal) in [
        ("Self :: Unit", "unit"),
        ("Self :: EmptyTuple (..)", "empty tuple"),
        ("Self :: Tuple (..)", "tuple"),
        ("Self :: EmptyRecord { .. }", "empty record"),
        ("Self :: Record { .. }", "record"),
    ] {
        assert!(emitted.contains(&format!(
            "& {pattern} => __ergonomics_debug_formatter0 . write_str (\"{literal}\")"
        )));
    }
    assert!(predicates(&implementation).is_empty());
    for forbidden in [
        "ref ",
        "first",
        "second",
        "debug_struct",
        "debug_tuple",
        "pad",
        "alternate",
    ] {
        assert!(!emitted.contains(forbidden), "{forbidden}");
    }
}

#[test]
fn mixed_variants_keep_native_policies_and_field_bounds_aligned() {
    let implementation = expansion(
        r#"enum Event<T, H> {
            First(T),
            #[debug(literal = "hidden")] Hidden(H),
            Second { value: u8, #[debug(redact)] secret: H },
            #[debug(literal = "hidden record")] Record { payload: H },
            Last(#[debug(summary = summarize)] H, T),
        }"#,
    );
    assert_eq!(
        predicates(&implementation),
        [
            "T : :: core :: fmt :: Debug",
            "u8 : :: core :: fmt :: Debug"
        ]
    );
    let emitted = body(&implementation);
    for native in [
        "debug_tuple (\"First\")",
        "debug_struct (\"Second\")",
        "debug_tuple (\"Last\")",
    ] {
        assert!(emitted.contains(native), "{native}");
    }
    assert_eq!(emitted.matches("summarize (").count(), 1);
    assert!(!emitted.contains("payload"));
}

#[test]
fn only_native_summary_inputs_enter_callback_liveness_witnesses() {
    let emitted = expand(
        syn::parse_str(
            r#"enum Event<Hidden, Visible> {
            #[debug(literal = "hidden")] First(Hidden),
            Value(#[debug(summary = summarize, flatten(count))] Visible),
            #[debug(literal = "hidden again")] Last { value: Hidden },
        }"#,
        )
        .unwrap(),
    )
    .unwrap()
    .to_string();
    assert!(emitted.contains("__ergonomics_debug_value0 : & Visible"));
    assert!(!emitted.contains(": & Hidden"));
    assert!(emitted.contains("& __ergonomics_debug_view0 . count"));
    assert!(!emitted.contains("Hidden : :: core :: fmt :: Debug"));
}

#[test]
fn literals_satisfy_explicit_mode_without_payload_policies() {
    let implementation = expansion(
        r#"#[debug(explicit)] enum Event<T> {
            #[debug(literal = "Notification([redacted])")] Notification(T),
            Gap { #[debug(show)] count: usize },
        }"#,
    );
    assert_eq!(
        predicates(&implementation),
        ["usize : :: core :: fmt :: Debug"]
    );
    assert!(error(
        r#"#[debug(explicit)] enum Event<T> {
            #[debug(literal = "hidden")] Hidden(T), Value(T),
        }"#,
    )
    .contains("Debug explicit mode requires"));
}

#[test]
fn literal_text_is_data_including_empty_raw_unicode_and_capture_like_text() {
    for literal in ["\"\"", "\"{secret:?}\\n🦀\"", "r#\"\\n{value}\"#"] {
        let implementation = expansion(&format!(
            "enum Event<T> {{ #[debug(literal = {literal})] Value(T) }}"
        ));
        let emitted = body(&implementation);
        assert!(emitted.contains("write_str"));
        assert!(!emitted.contains("format !"));
        assert!(!emitted.contains("format_args !"));
        assert!(predicates(&implementation).is_empty());
    }
}

#[test]
fn literal_bounds_keep_the_existing_override_contract() {
    for (option, expected) in [
        ("bound()", vec![]),
        ("bound(T: Marker)", vec!["T : Marker"]),
    ] {
        let implementation = expansion(&format!(
            "#[debug({option})] enum E<T> {{ #[debug(literal = \"hidden\")] Hidden(T), Shown(u8) }}"
        ));
        assert_eq!(predicates(&implementation), expected);
    }
    let implementation = expansion(
        r#"enum E<'a, T, const N: usize> where T: 'a {
            #[debug(literal = "hidden")] Hidden(&'a [T; N]),
        }"#,
    );
    assert_eq!(predicates(&implementation), ["T : 'a"]);
}

#[test]
fn container_layout_modes_only_style_native_variants() {
    let emitted = body(&expansion(
        r#"#[debug(named, non_exhaustive)] enum E<T> {
            #[debug(literal = "flat")] Hidden(T),
            Native(#[debug(omit)] T),
            Idle,
        }"#,
    ));
    assert!(emitted
        .contains("Self :: Hidden (..) => __ergonomics_debug_formatter0 . write_str (\"flat\")"));
    assert!(emitted.contains("debug_struct (\"Native\")"));
    assert!(emitted.contains("write_str (\"Idle\")"));
    assert_eq!(emitted.matches("finish_non_exhaustive ()").count(), 1);
}

#[test]
fn literal_only_expansion_has_no_runtime_helpers_or_lint_allowances() {
    let output = expand(
        syn::parse_str(
            r#"enum Event<__ergonomics_debug_formatter0> {
            #[debug(literal = "fixed")] r#type(__ergonomics_debug_formatter0),
        }"#,
        )
        .unwrap(),
    )
    .unwrap();
    let file: syn::File = syn::parse2(output.clone()).unwrap();
    assert_eq!(file.items.len(), 1);
    let emitted = output.to_string();
    assert!(emitted.contains("__ergonomics_debug_formatter1 : & mut"));
    assert!(emitted.contains("Self :: r#type (..)"));
    for forbidden in [
        ":: std", ":: alloc", "allow", "unsafe", "format !", "clone", "Deref",
    ] {
        assert!(!emitted.contains(forbidden), "{forbidden}");
    }
}
