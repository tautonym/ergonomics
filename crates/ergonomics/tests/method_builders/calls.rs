#![forbid(deprecated)]

use super::support::Converted;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

#[derive(Debug, PartialEq, Eq)]
struct Receipt {
    topic: String,
    attempts: u8,
    key: Option<String>,
}

struct Dispatcher {
    sent: usize,
    capacity: usize,
}

#[ergonomics::builder]
impl Dispatcher {
    const DEFAULT_CAPACITY: usize = 8;

    #[builder]
    fn new(#[builder(default = Self::DEFAULT_CAPACITY)] capacity: usize) -> Self {
        Self { sent: 0, capacity }
    }

    #[builder]
    fn send(
        &mut self,
        #[builder(into)] topic: String,
        #[builder(default = 3)] attempts: u8,
        #[builder(into)] key: Option<String>,
    ) -> Result<Receipt, Receipt> {
        let receipt = Receipt {
            topic,
            attempts,
            key,
        };
        if attempts == 0 || self.sent == self.capacity {
            return Err(receipt);
        }
        self.sent += 1;
        Ok(receipt)
    }

    #[builder]
    fn sent(&self) -> usize {
        self.sent
    }
}

#[test]
fn methods_and_constructor_share_one_impl_without_changing_direct_calls() {
    let mut direct = Dispatcher::new(8);
    let mut named = Dispatcher::builder().build();
    assert_eq!(
        named.send_builder().key("tenant").topic("events").call(),
        direct.send(String::from("events"), 3, Some(String::from("tenant")))
    );
    assert_eq!(named.sent_builder().call(), direct.sent());
    assert_eq!(named.capacity, 8);
}

#[test]
fn validation_returns_the_authored_error_without_mutation() {
    let mut dispatcher = Dispatcher::builder().build();
    let topic = String::from("rejected");
    let allocation = topic.as_ptr();
    let failure = dispatcher
        .send_builder()
        .topic(topic)
        .attempts(0)
        .call()
        .unwrap_err();
    assert_eq!(failure.topic.as_ptr(), allocation);
    assert_eq!(dispatcher.sent, 0);
    assert_eq!(failure.attempts, 0);
    assert_eq!(failure.key, None);
}

#[test]
fn conversion_is_performed_once_at_the_setter() {
    let conversions = Arc::new(AtomicUsize::new(0));
    let mut dispatcher = Dispatcher::builder().build();
    let builder = dispatcher.send_builder().topic(Converted {
        conversions: conversions.clone(),
    });
    assert_eq!(conversions.load(Ordering::SeqCst), 1);
    assert_eq!(builder.call().unwrap().topic, "converted");
    assert_eq!(conversions.load(Ordering::SeqCst), 1);
}

static EVENTS: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());

fn default_value(name: &'static str, value: usize) -> usize {
    EVENTS.lock().unwrap().push(name);
    value
}

struct Ordered;

#[ergonomics::builder]
impl Ordered {
    #[builder]
    fn invoke(
        &self,
        #[builder(default = default_value("first", 1))] first: usize,
        #[builder(default = default_value("second", 2))] second: usize,
        #[builder(default = default_value("third", 3))] third: usize,
    ) -> [usize; 3] {
        EVENTS.lock().unwrap().push("body");
        [first, second, third]
    }
}

#[test]
fn defaults_follow_parameter_order_and_abandonment_runs_no_work() {
    EVENTS.lock().unwrap().clear();
    let owner = Ordered;
    drop(owner.invoke_builder());
    let builder = owner.invoke_builder().second(20);
    assert!(EVENTS.lock().unwrap().is_empty());
    assert_eq!(builder.call(), [1, 20, 3]);
    assert_eq!(*EVENTS.lock().unwrap(), ["first", "third", "body"]);
}

static OPTIONAL_DEFAULTS: AtomicUsize = AtomicUsize::new(0);
fn fallback() -> String {
    OPTIONAL_DEFAULTS.fetch_add(1, Ordering::SeqCst);
    String::from("fallback")
}

struct Labels;
#[ergonomics::builder]
impl Labels {
    #[builder]
    fn select(
        &self,
        #[builder(default = Some(fallback()), into)] label: Option<String>,
    ) -> Option<String> {
        label
    }
}

#[test]
fn explicit_none_and_supplied_values_suppress_optional_defaults() {
    OPTIONAL_DEFAULTS.store(0, Ordering::SeqCst);
    let labels = Labels;
    assert_eq!(labels.select_builder().maybe_label(None).call(), None);
    assert_eq!(
        labels.select_builder().label("chosen").call().as_deref(),
        Some("chosen")
    );
    assert_eq!(OPTIONAL_DEFAULTS.load(Ordering::SeqCst), 0);
    assert_eq!(labels.select_builder().call().as_deref(), Some("fallback"));
    assert_eq!(OPTIONAL_DEFAULTS.load(Ordering::SeqCst), 1);
}

struct Value;
#[ergonomics::builder]
impl Value {
    #[builder]
    #[allow(
        clippy::wrong_self_convention,
        reason = "Preserve the former receiver rejection fixture as a positive case."
    )]
    fn new(&self) -> Self {
        Self
    }
}

#[test]
fn formerly_rejected_constructor_receiver_is_an_instance_method() {
    let value = Value;
    let _: Value = value.new();
    let _: Value = value.new_builder().call();
}
