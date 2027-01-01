type Alias<T> = Option<T>;

#[derive(ergonomics::Patch)]
struct Metadata {
    #[patch(into)]
    label: Option<String>,
    #[patch]
    nested: core::option::Option<Option<u8>>,
    #[patch]
    code: std::option::Option<u16>,
    #[patch]
    alias: Alias<u8>,
}

fn original() -> Metadata {
    Metadata {
        label: Some("original".into()),
        nested: Some(Some(1)),
        code: Some(2),
        alias: Some(3),
    }
}

#[test]
fn omission_set_exact_option_and_clear_are_distinct_requests() {
    let retained = MetadataPatch::new().apply(original());
    assert_eq!(retained.label.as_deref(), Some("original"));

    let replaced = MetadataPatch::new().label("replacement").apply(original());
    assert_eq!(replaced.label.as_deref(), Some("replacement"));

    let exact = MetadataPatch::new()
        .maybe_label(Some("exact".into()))
        .apply(original());
    assert_eq!(exact.label.as_deref(), Some("exact"));

    let cleared = MetadataPatch::new().clear_label().apply(original());
    let absent = MetadataPatch::new().maybe_label(None).apply(original());
    assert!(cleared.label.is_none());
    assert!(absent.label.is_none());
}

#[test]
fn nested_options_keep_all_three_outer_patch_states() {
    let untouched = MetadataPatch::new().apply(original());
    let set_none = MetadataPatch::new().nested(None).apply(original());
    let cleared = MetadataPatch::new().clear_nested().apply(original());
    let explicit = MetadataPatch::new()
        .maybe_nested(Some(Some(9)))
        .apply(original());

    assert_eq!(untouched.nested, Some(Some(1)));
    assert_eq!(set_none.nested, Some(None));
    assert_eq!(cleared.nested, None);
    assert_eq!(explicit.nested, Some(Some(9)));
}

#[test]
fn a_clear_request_is_not_an_empty_patch_even_if_the_field_is_already_none() {
    let mut value = original();
    value.label = None;
    let patch = MetadataPatch::new().clear_label();
    assert!(!patch.is_empty());
    assert!(patch.apply(value).label.is_none());
}

#[test]
fn repeated_optional_setters_replace_the_pending_request() {
    let value = MetadataPatch::new()
        .label("first")
        .clear_label()
        .maybe_label(None)
        .label("last")
        .code(7)
        .clear_code()
        .maybe_code(Some(8))
        .apply(original());
    assert_eq!(value.label.as_deref(), Some("last"));
    assert_eq!(value.code, Some(8));
}

#[test]
fn option_aliases_remain_exact_fields_without_syntax_based_inference() {
    let value = MetadataPatch::new().alias(None).apply(original());
    assert_eq!(value.alias, None);
    assert_eq!(value.code, Some(2));
}
