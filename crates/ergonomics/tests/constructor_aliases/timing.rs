use std::cell::RefCell;

thread_local! {
    static EVENTS: RefCell<Vec<&'static str>> = const { RefCell::new(Vec::new()) };
}

fn event(name: &'static str) -> usize {
    EVENTS.with(|events| events.borrow_mut().push(name));
    1
}

fn take_events() -> Vec<&'static str> {
    EVENTS.with(|events| std::mem::take(&mut *events.borrow_mut()))
}

struct Converted(u8);

impl From<u8> for Converted {
    fn from(value: u8) -> Self {
        event("setter");
        Self(value)
    }
}

type Reply<T> = core::result::Result<T, &'static str>;

struct Config {
    value: u8,
    first: usize,
    second: usize,
    label: Option<&'static str>,
}

#[ergonomics::builder]
impl Config {
    #[builder]
    fn new(
        #[builder(into)] value: Converted,
        #[builder(default = event("first"))] first: usize,
        #[builder(default = event("second"))] second: usize,
        label: Option<&'static str>,
    ) -> Reply<Self> {
        event("constructor");
        Ok(Self {
            value: value.0,
            first,
            second,
            label,
        })
    }
}

#[test]
fn conversion_defaults_and_constructor_keep_their_observable_order() {
    take_events();
    let pending = Config::builder().value(7_u8);
    assert_eq!(take_events(), ["setter"]);
    let value = pending.build().unwrap();
    assert_eq!(take_events(), ["first", "second", "constructor"]);
    assert_eq!((value.value, value.first, value.second), (7, 1, 1));
    assert_eq!(value.label, None);
}

#[test]
fn explicit_values_and_none_suppress_omitted_defaults() {
    take_events();
    let value = Config::builder()
        .second(8)
        .maybe_label(None)
        .first(4)
        .value(9_u8)
        .build()
        .unwrap();
    assert_eq!(take_events(), ["setter", "constructor"]);
    assert_eq!((value.value, value.first, value.second), (9, 4, 8));
    assert_eq!(value.label, None);
}

#[test]
fn abandoning_a_builder_evaluates_no_defaults_or_constructor() {
    take_events();
    let pending = Config::builder().value(5_u8);
    assert_eq!(take_events(), ["setter"]);
    drop(pending);
    assert!(take_events().is_empty());
}

struct CalledAt(&'static std::panic::Location<'static>);

#[ergonomics::builder]
impl CalledAt {
    #[builder]
    #[track_caller]
    fn new() -> Reply<Self> {
        Ok(Self(std::panic::Location::caller()))
    }
}

#[test]
fn track_caller_still_points_to_the_build_call() {
    let expected = line!() + 1;
    let value = CalledAt::builder().build().unwrap();
    assert_eq!(value.0.file(), file!());
    assert_eq!(value.0.line(), expected);
}
