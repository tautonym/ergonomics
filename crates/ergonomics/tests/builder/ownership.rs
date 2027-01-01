use ergonomics::Builder;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

struct CountedText {
    value: &'static str,
    conversions: Arc<AtomicUsize>,
}

impl From<CountedText> for String {
    fn from(value: CountedText) -> Self {
        value.conversions.fetch_add(1, Ordering::SeqCst);
        String::from(value.value)
    }
}

#[derive(Builder)]
struct Conversions {
    #[builder(into)]
    name: String,
    #[builder(into)]
    note: Option<String>,
}

#[test]
fn explicitly_requested_conversions_run_once_at_setter_time() {
    let conversions = Arc::new(AtomicUsize::new(0));
    let builder = Conversions::builder().name(CountedText {
        value: "name",
        conversions: Arc::clone(&conversions),
    });
    assert_eq!(conversions.load(Ordering::SeqCst), 1);

    let builder = builder.note(CountedText {
        value: "note",
        conversions: Arc::clone(&conversions),
    });
    assert_eq!(conversions.load(Ordering::SeqCst), 2);

    let value = builder.build();
    assert_eq!(value.name, "name");
    assert_eq!(value.note.as_deref(), Some("note"));
    assert_eq!(conversions.load(Ordering::SeqCst), 2);
}

#[test]
fn optional_into_still_has_an_exact_maybe_setter() {
    let value = Conversions::builder().name("name").maybe_note(None).build();
    assert!(value.note.is_none());

    let value = Conversions::builder()
        .name("name")
        .maybe_note(Some(String::from("owned")))
        .build();
    assert_eq!(value.note.as_deref(), Some("owned"));
}

#[derive(Builder)]
struct RequiredOption {
    #[builder(required)]
    choice: Option<u32>,
}

#[test]
fn required_option_accepts_an_explicit_none_or_some() {
    let absent = RequiredOption::builder().choice(None).build();
    let present = RequiredOption::builder().choice(Some(7)).build();
    assert_eq!(absent.choice, None);
    assert_eq!(present.choice, Some(7));
}

struct Tracked {
    value: u32,
    drops: Arc<AtomicUsize>,
}

impl Drop for Tracked {
    fn drop(&mut self) {
        self.drops.fetch_add(1, Ordering::SeqCst);
    }
}

#[derive(Builder)]
struct Envelope<T> {
    payload: T,
    marker: u8,
    additional: Option<T>,
}

#[test]
fn building_moves_non_clone_payloads_without_dropping_them() {
    let drops = Arc::new(AtomicUsize::new(0));
    let value = Envelope::builder()
        .payload(Tracked {
            value: 41,
            drops: Arc::clone(&drops),
        })
        .additional(Tracked {
            value: 42,
            drops: Arc::clone(&drops),
        })
        .marker(3)
        .build();
    assert_eq!(drops.load(Ordering::SeqCst), 0);
    assert_eq!(value.payload.value, 41);
    assert_eq!(value.additional.as_ref().map(|item| item.value), Some(42));
    assert_eq!(value.marker, 3);
    drop(value);
    assert_eq!(drops.load(Ordering::SeqCst), 2);
}

#[test]
fn dropping_an_unfinished_builder_drops_supplied_values_once() {
    let drops = Arc::new(AtomicUsize::new(0));
    let builder = Envelope::builder().payload(Tracked {
        value: 11,
        drops: Arc::clone(&drops),
    });
    assert_eq!(drops.load(Ordering::SeqCst), 0);
    drop(builder);
    assert_eq!(drops.load(Ordering::SeqCst), 1);
}
