use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

#[derive(ergonomics::Patch)]
struct Options {
    #[patch]
    retries: u8,
    #[patch(into)]
    label: String,
    retained: Vec<u8>,
}

fn original() -> Options {
    Options {
        retries: 2,
        label: String::from("original"),
        retained: vec![1, 2, 3],
    }
}

#[test]
fn an_empty_patch_preserves_every_field_and_allocation() {
    let value = original();
    let label = value.label.as_ptr();
    let retained = value.retained.as_ptr();
    let patch = OptionsPatch::new();
    assert!(patch.is_empty());
    let value = patch.apply(value);
    assert_eq!(value.retries, 2);
    assert_eq!(value.label.as_ptr(), label);
    assert_eq!(value.retained.as_ptr(), retained);
}

#[test]
fn selected_replacements_preserve_unselected_values() {
    let value = original();
    let retained = value.retained.as_ptr();
    let patch = OptionsPatch::default().retries(4).label("updated");
    assert!(!patch.is_empty());
    let value = patch.apply(value);
    assert_eq!(value.retries, 4);
    assert_eq!(value.label, "updated");
    assert_eq!(value.retained, [1, 2, 3]);
    assert_eq!(value.retained.as_ptr(), retained);
}

#[test]
fn repeated_setters_use_the_last_requested_value() {
    let value = OptionsPatch::new()
        .retries(3)
        .label("first")
        .retries(7)
        .label("last")
        .apply(original());
    assert_eq!(value.retries, 7);
    assert_eq!(value.label, "last");
}

#[test]
fn is_empty_observes_requests_without_comparing_target_values() {
    let patch = OptionsPatch::new().retries(2);
    assert!(!patch.is_empty());
    assert_eq!(patch.apply(original()).retries, 2);
}

struct Incoming {
    conversions: Arc<AtomicUsize>,
}

impl From<Incoming> for String {
    fn from(value: Incoming) -> Self {
        value.conversions.fetch_add(1, Ordering::SeqCst);
        "converted".into()
    }
}

#[test]
fn selected_conversion_runs_once_when_the_setter_is_called() {
    let conversions = Arc::new(AtomicUsize::new(0));
    let patch = OptionsPatch::new().label(Incoming {
        conversions: Arc::clone(&conversions),
    });
    assert_eq!(conversions.load(Ordering::SeqCst), 1);
    let value = patch.apply(original());
    assert_eq!(value.label, "converted");
    assert_eq!(conversions.load(Ordering::SeqCst), 1);
}
