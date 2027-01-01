use super::CountedText;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

#[derive(Debug, PartialEq, Eq)]
struct Receipt {
    topic: String,
    attempts: u8,
    key: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
struct ZeroAttempts;

#[ergonomics::builder]
fn send_message(
    #[builder(into)] topic: String,
    #[builder(default = 3)] attempts: u8,
    #[builder(into)] key: Option<String>,
) -> Result<Receipt, ZeroAttempts> {
    if attempts == 0 {
        return Err(ZeroAttempts);
    }
    Ok(Receipt {
        topic,
        attempts,
        key,
    })
}

#[test]
fn direct_and_named_calls_preserve_the_same_contract() {
    let direct = send_message(String::from("audit"), 3, Some(String::from("workspace")));
    let named = send_message_builder()
        .key("workspace")
        .topic("audit")
        .call();
    assert_eq!(named, direct);
    assert_eq!(
        send_message_builder().topic("audit").call(),
        Ok(Receipt {
            topic: String::from("audit"),
            attempts: 3,
            key: None,
        })
    );
}

#[test]
fn validation_is_executed_by_the_original_function() {
    assert_eq!(
        send_message_builder().topic("audit").attempts(0).call(),
        Err(ZeroAttempts)
    );
    assert_eq!(
        send_message(String::from("audit"), 0, None),
        Err(ZeroAttempts)
    );
}

static CALL_ORDER: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());

fn record_default(name: &'static str, value: usize) -> usize {
    CALL_ORDER.lock().expect("order lock").push(name);
    value
}

#[ergonomics::builder]
fn ordered_inputs(
    #[builder(default = record_default("first", 1))] first: usize,
    #[builder(default = record_default("second", 2))] second: usize,
    #[builder(default = record_default("third", 3))] third: usize,
) -> [usize; 3] {
    CALL_ORDER.lock().expect("order lock").push("body");
    [first, second, third]
}

#[test]
fn defaults_are_lazy_skipped_when_supplied_and_evaluated_in_parameter_order() {
    CALL_ORDER.lock().expect("order lock").clear();
    let unfinished = ordered_inputs_builder();
    assert!(CALL_ORDER.lock().expect("order lock").is_empty());
    drop(unfinished);
    assert!(CALL_ORDER.lock().expect("order lock").is_empty());

    let builder = ordered_inputs_builder().second(20);
    assert!(CALL_ORDER.lock().expect("order lock").is_empty());
    assert_eq!(builder.call(), [1, 20, 3]);
    assert_eq!(
        *CALL_ORDER.lock().expect("order lock"),
        ["first", "third", "body"]
    );
}

static OPTIONAL_DEFAULTS: AtomicUsize = AtomicUsize::new(0);

fn optional_default() -> String {
    OPTIONAL_DEFAULTS.fetch_add(1, Ordering::SeqCst);
    String::from("fallback")
}

#[ergonomics::builder]
fn optional_label(
    #[builder(default = Some(optional_default()), into)] label: Option<String>,
) -> Option<String> {
    label
}

#[test]
fn explicit_none_suppresses_an_optional_default() {
    OPTIONAL_DEFAULTS.store(0, Ordering::SeqCst);
    assert_eq!(optional_label_builder().maybe_label(None).call(), None);
    assert_eq!(OPTIONAL_DEFAULTS.load(Ordering::SeqCst), 0);
    assert_eq!(
        optional_label_builder().label("chosen").call().as_deref(),
        Some("chosen")
    );
    assert_eq!(OPTIONAL_DEFAULTS.load(Ordering::SeqCst), 0);
    assert_eq!(optional_label_builder().call().as_deref(), Some("fallback"));
    assert_eq!(OPTIONAL_DEFAULTS.load(Ordering::SeqCst), 1);
}

#[test]
fn requested_conversions_happen_at_setter_time() {
    let conversions = Arc::new(AtomicUsize::new(0));
    let builder = send_message_builder().topic(CountedText {
        text: "audit",
        conversions: Arc::clone(&conversions),
    });
    assert_eq!(conversions.load(Ordering::SeqCst), 1);
    let receipt = builder.call().expect("valid input");
    assert_eq!(receipt.topic, "audit");
    assert_eq!(conversions.load(Ordering::SeqCst), 1);
}
