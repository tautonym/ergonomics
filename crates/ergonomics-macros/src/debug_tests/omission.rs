use super::*;

#[test]
fn skipped_named_fields_have_no_access_label_or_bound() {
    let implementation =
        expansion("struct Config<T> { ready: bool, #[debug(skip)] credentials: T }");
    let emitted = body(&implementation);
    assert!(emitted.contains("field (\"ready\" , & & self . ready)"));
    assert!(!emitted.contains("credentials"));
    assert!(emitted.contains("finish_non_exhaustive ()"));
    assert_eq!(
        predicates(&implementation),
        ["bool : :: core :: fmt :: Debug"]
    );
}

#[test]
fn skipped_tuple_fields_preserve_original_member_indices() {
    let implementation =
        expansion("struct Tuple<T>(#[debug(skip)] T, u8, #[debug(skip)] T, bool);");
    let emitted = body(&implementation);
    assert!(!emitted.contains("self . 0"));
    assert!(emitted.contains("self . 1"));
    assert!(!emitted.contains("self . 2"));
    assert!(emitted.contains("self . 3"));
    assert_eq!(emitted.matches(". field (").count(), 2);
    assert!(emitted.contains("finish_non_exhaustive ()"));
}

#[test]
fn skipped_enum_payloads_are_wildcards_and_only_change_their_variant() {
    let implementation = expansion(
        "enum Event<T> { Hidden { #[debug(skip)] payload: T, ready: bool }, Visible(u8), Unit }",
    );
    let emitted = body(&implementation);
    assert!(emitted.contains("payload : _ , ready : ref"));
    assert!(!emitted.contains("field (\"payload\""));
    assert_eq!(emitted.matches("ref __ergonomics_debug_field").count(), 2);
    assert_eq!(emitted.matches("finish_non_exhaustive ()").count(), 1);
    assert_eq!(emitted.matches(". finish ()").count(), 1);
    assert!(emitted.contains("write_str (\"Unit\")"));
}

#[test]
fn entirely_skipped_payloads_do_not_create_field_calls_or_bindings() {
    for declaration in [
        "struct Named<T> { #[debug(skip)] first: T, #[debug(skip)] second: T }",
        "struct Tuple<T>(#[debug(skip)] T, #[debug(skip)] T);",
        "enum Event<T> { Named { #[debug(skip)] value: T }, Tuple(#[debug(skip)] T) }",
    ] {
        let implementation = expansion(declaration);
        let emitted = body(&implementation);
        assert!(!emitted.contains(". field ("), "{declaration}");
        assert!(!emitted.contains("self ."), "{declaration}");
        assert!(!emitted.contains("ref "), "{declaration}");
        assert!(predicates(&implementation).is_empty(), "{declaration}");
        assert!(
            emitted.contains("finish_non_exhaustive ()"),
            "{declaration}"
        );
    }
}

#[test]
fn skipped_and_redacted_enum_fields_are_never_bound() {
    let implementation = expansion("enum Event<T> { Value(#[debug(skip)] T, #[debug(redact)] T) }");
    let emitted = body(&implementation);
    assert!(emitted.contains("& Self :: Value (_ , _ ,)"));
    assert!(!emitted.contains("ref "));
    assert_eq!(emitted.matches(". field (").count(), 1);
    assert!(emitted.contains("\"[redacted]\""));
    assert!(predicates(&implementation).is_empty());
}

#[test]
fn empty_and_unit_shapes_never_gain_an_omission_marker() {
    for declaration in [
        "struct Unit;",
        "struct Named {}",
        "struct Tuple();",
        "enum Empty {}",
        "enum Units { Unit, Named {}, Tuple() }",
    ] {
        let emitted = body(&expansion(declaration));
        assert!(!emitted.contains("finish_non_exhaustive"), "{declaration}");
    }
}
