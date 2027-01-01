use super::support::Converted;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

#[ergonomics::builder]
fn describe(value: impl AsRef<str>) -> usize {
    value.as_ref().len()
}

#[test]
fn formerly_rejected_impl_trait_function_is_supported() {
    assert_eq!(describe_builder().value("events").call(), 6);
    assert_eq!(describe(String::from("direct")), 6);
}

#[ergonomics::builder]
fn record(
    left: impl AsRef<str>,
    right: impl Into<String>,
    #[builder(default = 3)] attempts: usize,
    #[builder(into)] tag: Option<String>,
) -> (String, String, usize, Option<String>) {
    (left.as_ref().to_owned(), right.into(), attempts, tag)
}

#[ergonomics::builder]
fn required(#[builder(required)] value: impl Into<String>) -> String {
    value.into()
}

#[test]
fn independent_input_types_and_setter_order_preserve_arguments() {
    assert_eq!(
        record_builder()
            .right(String::from("right"))
            .tag("tenant")
            .attempts(9)
            .left("left")
            .call(),
        record("left", String::from("right"), 9, Some("tenant".into()))
    );
}

#[test]
fn concrete_optional_inputs_and_defaults_keep_their_policy() {
    assert_eq!(
        record_builder().left("left").right("right").call(),
        ("left".into(), "right".into(), 3, None)
    );
    assert_eq!(
        record_builder()
            .maybe_tag(None)
            .right("right")
            .left(String::from("left"))
            .call()
            .3,
        None
    );
}

#[test]
fn into_conversion_runs_in_the_function_not_the_setter() {
    let conversions = Arc::new(AtomicUsize::new(0));
    let value = String::from("owned");
    let pointer = value.as_ptr();
    let builder = required_builder().value(Converted {
        conversions: conversions.clone(),
        value,
    });
    assert_eq!(conversions.load(Ordering::SeqCst), 0);
    let result = builder.call();
    assert_eq!(conversions.load(Ordering::SeqCst), 1);
    assert_eq!(result.as_ptr(), pointer);
}

#[test]
fn explicit_required_accepts_values_without_clone_or_default() {
    let conversions = Arc::new(AtomicUsize::new(0));
    assert_eq!(
        required_builder()
            .value(Converted {
                conversions: conversions.clone(),
                value: "required".into(),
            })
            .call(),
        "required"
    );
    assert_eq!(conversions.load(Ordering::SeqCst), 1);
}
