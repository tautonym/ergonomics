use super::*;

#[test]
fn redacted_struct_fields_are_never_read() {
    let implementation = expansion(
        "#[debug(explicit)] struct Config<T> { #[debug(show)] ready: bool, #[debug(redact)] endpoint: T }",
    );
    let emitted = body(&implementation);
    assert!(emitted.contains("self . ready"));
    assert!(!emitted.contains("self . endpoint"));
    assert!(emitted.contains("\"[redacted]\""));
    assert_eq!(
        predicates(&implementation),
        ["bool : :: core :: fmt :: Debug"]
    );
}

#[test]
fn redacted_enum_payloads_are_not_bound() {
    let implementation = expansion(
        "enum Event<T> { Tuple(#[debug(redact)] T, u8), Named { #[debug(redact)] secret: T, flag: bool } }",
    );
    let emitted = body(&implementation);
    assert!(emitted.contains("& Self :: Tuple (_ , ref"));
    assert!(emitted.contains("secret : _ , flag : ref"));
    assert_eq!(emitted.matches("ref __ergonomics_debug_field").count(), 2);
}

#[test]
fn unit_and_empty_shapes_are_exhaustive() {
    assert!(body(&expansion("struct Unit;")).contains("write_str (\"Unit\")"));
    assert!(body(&expansion("struct Named {}")).contains("debug_struct (\"Named\")"));
    assert!(body(&expansion("struct Tuple();")).contains("debug_tuple (\"Tuple\")"));
    assert_eq!(body(&expansion("enum Empty {}")), "{ match * self { } }");
}

#[test]
fn raw_identifiers_have_readable_labels() {
    let emitted = body(&expansion("struct r#type { r#match: u8 }"));
    assert!(emitted.contains("debug_struct (\"type\")"));
    assert!(emitted.contains("field (\"match\""));
    let emitted = body(&expansion("enum Event { r#type { r#match: u8 } }"));
    assert!(emitted.contains("debug_struct (\"type\")"));
    assert!(emitted.contains("field (\"match\""));
}

#[test]
fn generated_names_avoid_authored_identifiers() {
    let implementation = expansion(
        "enum Event<__ergonomics_debug_formatter0> { Value { __ergonomics_debug_builder0: u8, __ergonomics_debug_field0: __ergonomics_debug_formatter0 } }",
    );
    let emitted = implementation.to_token_stream().to_string();
    assert!(emitted.contains("__ergonomics_debug_formatter1 : & mut :: core :: fmt :: Formatter"));
    assert!(emitted.contains("let mut __ergonomics_debug_builder1"));
    assert!(emitted.contains("ref __ergonomics_debug_field1"));
}

#[test]
fn emission_is_core_only_and_preserves_trait_scope() {
    let implementation = expansion("struct Config { value: Option<u8> }");
    let emitted = implementation.to_token_stream().to_string();
    assert!(emitted.contains(":: core :: fmt :: Debug for Config"));
    assert!(emitted.contains("-> :: core :: fmt :: Result"));
    assert!(!emitted.contains(":: std"));
    assert!(!emitted.contains(":: alloc"));
    assert!(!emitted.contains("unsafe"));
}
