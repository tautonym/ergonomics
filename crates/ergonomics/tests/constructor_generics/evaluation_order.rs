use super::payload;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

thread_local! {
    static EVENTS: RefCell<Vec<&'static str>> = const { RefCell::new(Vec::new()) };
}

fn record(event: &'static str) {
    EVENTS.with(|events| events.borrow_mut().push(event));
}

fn take_events() -> Vec<&'static str> {
    EVENTS.with(|events| std::mem::take(&mut *events.borrow_mut()))
}

fn default_number(event: &'static str, value: usize) -> usize {
    record(event);
    value
}

fn default_label() -> String {
    record("label");
    String::from("fallback")
}

struct LabelInput(String);

impl From<LabelInput> for String {
    fn from(input: LabelInput) -> Self {
        record("into");
        input.0
    }
}

struct Timed<'a, T> {
    data: T,
    range: (usize, usize),
    label: Option<String>,
    counter: &'a Cell<usize>,
}

#[ergonomics::builder]
impl<'a, T> Timed<'a, T> {
    #[builder]
    fn new(
        input: T,
        calls: &'a Cell<usize>,
        #[builder(default = default_number("minimum", 1))] minimum: usize,
        #[builder(default = default_number("maximum", 8))] maximum: usize,
        #[builder(default = Some(default_label()), into)] label: Option<String>,
    ) -> Self {
        record("constructor");
        calls.set(calls.get() + 1);
        Self {
            data: input,
            range: (minimum, maximum),
            label,
            counter: calls,
        }
    }
}

#[test]
fn dropping_an_unfinished_builder_runs_no_default_or_constructor() {
    take_events();
    let drops = Rc::new(Cell::new(0));
    let calls = Cell::new(0);
    let pending = Timed::builder().input(payload(&drops)).calls(&calls);
    assert!(take_events().is_empty());
    drop(pending);

    assert_eq!(drops.get(), 1);
    assert_eq!(calls.get(), 0);
    assert!(take_events().is_empty());
}

#[test]
fn conversions_happen_at_the_setter_and_defaults_at_build() {
    take_events();
    let drops = Rc::new(Cell::new(0));
    let calls = Cell::new(0);
    let input = payload(&drops);
    let allocation = input.bytes.as_ptr();
    let pending = Timed::builder()
        .input(input)
        .calls(&calls)
        .maximum(20)
        .label(LabelInput(String::from("chosen")));
    assert_eq!(take_events(), ["into"]);
    assert_eq!(calls.get(), 0);

    let value = pending.build();
    assert_eq!(take_events(), ["minimum", "constructor"]);
    assert_eq!(value.range, (1, 20));
    assert_eq!(value.label.as_deref(), Some("chosen"));
    assert!(std::ptr::eq(value.counter, &calls));
    assert_eq!(calls.get(), 1);
    assert_eq!(value.data.bytes.as_ptr(), allocation);
    assert_eq!(drops.get(), 0);
    drop(value);
    assert_eq!(drops.get(), 1);
}

#[test]
fn omitted_defaults_run_in_parameter_order() {
    take_events();
    let calls = Cell::new(0);
    let value = Timed::builder().input(5).calls(&calls).build();
    assert_eq!(
        take_events(),
        ["minimum", "maximum", "label", "constructor"]
    );
    assert_eq!(value.range, (1, 8));
    assert_eq!(value.label.as_deref(), Some("fallback"));
    assert_eq!(value.data, 5);
    assert_eq!(calls.get(), 1);
}

#[test]
fn explicit_none_suppresses_the_optional_default() {
    take_events();
    let calls = Cell::new(0);
    let value = Timed::builder()
        .input(5)
        .calls(&calls)
        .maybe_label(None)
        .build();
    assert_eq!(take_events(), ["minimum", "maximum", "constructor"]);
    assert!(value.label.is_none());
    assert_eq!(calls.get(), 1);
}
