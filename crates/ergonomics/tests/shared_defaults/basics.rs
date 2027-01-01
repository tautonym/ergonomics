use ergonomics::{Builder as NamedBuilder, Default as ValueDefault};

#[derive(ValueDefault, NamedBuilder)]
#[default(builder)]
struct RetryOptions {
    #[builder(default = 3)]
    attempts: u8,
    #[builder(default = String::from("primary"))]
    name: String,
    #[builder(default)]
    disabled: bool,
}

#[test]
fn one_field_policy_serves_default_and_builder() {
    let direct = RetryOptions::default();
    let built = RetryOptions::builder().build();
    assert_eq!((direct.attempts, built.attempts), (3, 3));
    assert_eq!((&*direct.name, &*built.name), ("primary", "primary"));
    assert!(!direct.disabled && !built.disabled);
}

#[derive(NamedBuilder, ValueDefault)]
#[default(builder)]
struct Reversed {
    #[builder(default = 9)]
    value: u8,
}

#[test]
fn renamed_derives_work_in_the_reverse_order() {
    assert_eq!(Reversed::default().value, 9);
    assert_eq!(Reversed::builder().build().value, 9);
}

#[derive(ValueDefault)]
#[default(builder)]
struct Standalone {
    #[builder(default = 5)]
    value: u8,
}

#[test]
fn reading_the_policy_does_not_require_a_generated_builder() {
    assert_eq!(Standalone::default().value, 5);
}

#[derive(ValueDefault, NamedBuilder)]
#[default(builder)]
struct IndependentInputs {
    #[default(11)]
    required: u8,
    #[builder(required)]
    required_option: Option<u8>,
    #[default(Some(13))]
    implicit_option: Option<u8>,
    #[builder(default = Some(17))]
    shared_option: Option<u8>,
}

#[test]
fn unshared_fields_keep_their_default_and_builder_policies() {
    let direct = IndependentInputs::default();
    assert_eq!(direct.required, 11);
    assert!(direct.required_option.is_none());
    assert_eq!(direct.implicit_option, Some(13));
    assert_eq!(direct.shared_option, Some(17));
    let built = IndependentInputs::builder()
        .required(19)
        .required_option(None)
        .build();
    assert_eq!(built.required, 19);
    assert!(built.required_option.is_none());
    assert!(built.implicit_option.is_none());
    assert_eq!(built.shared_option, Some(17));
}

#[test]
fn explicit_none_suppresses_a_shared_some_default() {
    let built = IndependentInputs::builder()
        .required(1)
        .required_option(Some(2))
        .maybe_shared_option(None)
        .build();
    assert!(built.shared_option.is_none());
}

#[derive(ValueDefault, NamedBuilder)]
#[default(builder)]
struct Empty {}

#[test]
fn empty_named_records_need_no_synthetic_default_values() {
    let _: Empty = Empty::default();
    let _: Empty = Empty::builder().build();
}
