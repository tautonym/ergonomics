use super::support::Converted;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

struct Service(u8);
#[ergonomics::builder]
impl Service {
    #[builder]
    fn run(&self, value: impl Into<String>) -> String {
        value.into()
    }
}

#[test]
fn formerly_rejected_impl_trait_method_is_supported() {
    let service = Service(7);
    assert_eq!(service.run_builder().value("events").call(), "events");
    assert_eq!(service.run(String::from("direct")), "direct");
    assert_eq!(service.0, 7);
}

#[derive(Default)]
struct Sink {
    calls: usize,
}

#[ergonomics::builder]
impl Sink {
    #[builder]
    fn record(
        &mut self,
        left: impl AsRef<str>,
        right: impl Into<String>,
        #[builder(default = 3)] attempts: usize,
        #[builder(into)] tag: Option<String>,
    ) -> (String, String, usize, Option<String>) {
        self.calls += 1;
        (left.as_ref().to_owned(), right.into(), attempts, tag)
    }

    #[builder]
    fn required(&self, #[builder(required)] value: impl Into<String>) -> String {
        value.into()
    }
}

#[test]
fn independent_input_types_and_mixed_setter_orders_preserve_arguments() {
    let mut direct = Sink::default();
    let mut named = Sink::default();
    assert_eq!(
        named
            .record_builder()
            .right(String::from("right"))
            .tag("tenant")
            .attempts(9)
            .left("left")
            .call(),
        direct.record("left", String::from("right"), 9, Some("tenant".into()))
    );
    assert_eq!((named.calls, direct.calls), (1, 1));
}

#[test]
fn concrete_optional_inputs_and_defaults_keep_their_existing_policy() {
    let mut sink = Sink::default();
    assert_eq!(
        sink.record_builder().left("left").right("right").call(),
        ("left".into(), "right".into(), 3, None)
    );
    assert_eq!(
        sink.record_builder()
            .maybe_tag(None)
            .right("right")
            .left(String::from("left"))
            .call()
            .3,
        None
    );
    assert_eq!(sink.calls, 2);
}

#[test]
fn into_bound_conversion_runs_in_the_method_not_the_setter() {
    let conversions = Arc::new(AtomicUsize::new(0));
    let service = Service(0);
    let value = String::from("owned");
    let pointer = value.as_ptr();
    let builder = service.run_builder().value(Converted {
        conversions: conversions.clone(),
        value,
    });
    assert_eq!(conversions.load(Ordering::SeqCst), 0);
    let result = builder.call();
    assert_eq!(conversions.load(Ordering::SeqCst), 1);
    assert_eq!(result.as_ptr(), pointer);
}

#[test]
fn explicit_required_is_valid_without_clone_or_default_bounds() {
    let conversions = Arc::new(AtomicUsize::new(0));
    let result = Sink::default()
        .required_builder()
        .value(Converted {
            conversions: conversions.clone(),
            value: "required".into(),
        })
        .call();
    assert_eq!(result, "required");
    assert_eq!(conversions.load(Ordering::SeqCst), 1);
}
