use ergonomics::Builder;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

#[derive(Builder)]
struct Request {
    #[builder(into)]
    name: String,
    #[builder(default = 25)]
    page_size: usize,
    cursor: Option<String>,
    #[builder(default)]
    archived: bool,
}

#[test]
fn required_inputs_and_defaults_produce_a_normal_value() {
    let request = Request::builder().name("inbox").build();
    assert_eq!(request.name, "inbox");
    assert_eq!(request.page_size, 25);
    assert!(request.cursor.is_none());
    assert!(!request.archived);
}

#[test]
fn setters_can_be_called_in_a_different_order() {
    let request = Request::builder()
        .archived(true)
        .cursor(String::from("next-page"))
        .page_size(50)
        .name("history")
        .build();
    assert_eq!(request.name, "history");
    assert_eq!(request.page_size, 50);
    assert_eq!(request.cursor.as_deref(), Some("next-page"));
    assert!(request.archived);
}

#[test]
fn optional_setter_accepts_an_existing_option() {
    let cursor = Some(String::from("saved"));
    let request = Request::builder()
        .name(String::from("history"))
        .maybe_cursor(cursor)
        .build();
    assert_eq!(request.cursor.as_deref(), Some("saved"));

    let request = Request::builder().name("empty").maybe_cursor(None).build();
    assert!(request.cursor.is_none());
}

static EXPRESSION_DEFAULT_CALLS: AtomicUsize = AtomicUsize::new(0);

fn counted_default() -> String {
    EXPRESSION_DEFAULT_CALLS.fetch_add(1, Ordering::SeqCst);
    String::from("generated")
}

#[derive(Builder)]
struct ExpressionDefault {
    required: u8,
    #[builder(default = counted_default())]
    label: String,
}

#[test]
fn expression_defaults_are_lazy_and_only_run_for_omitted_inputs() {
    EXPRESSION_DEFAULT_CALLS.store(0, Ordering::SeqCst);

    let unfinished = ExpressionDefault::builder();
    assert_eq!(EXPRESSION_DEFAULT_CALLS.load(Ordering::SeqCst), 0);
    drop(unfinished);
    assert_eq!(EXPRESSION_DEFAULT_CALLS.load(Ordering::SeqCst), 0);

    let supplied = ExpressionDefault::builder()
        .required(1)
        .label(String::from("supplied"))
        .build();
    assert_eq!(supplied.required, 1);
    assert_eq!(supplied.label, "supplied");
    assert_eq!(EXPRESSION_DEFAULT_CALLS.load(Ordering::SeqCst), 0);

    let builder = ExpressionDefault::builder().required(2);
    assert_eq!(EXPRESSION_DEFAULT_CALLS.load(Ordering::SeqCst), 0);
    let omitted = builder.build();
    assert_eq!(omitted.required, 2);
    assert_eq!(omitted.label, "generated");
    assert_eq!(EXPRESSION_DEFAULT_CALLS.load(Ordering::SeqCst), 1);
}

static TRAIT_DEFAULT_CALLS: AtomicUsize = AtomicUsize::new(0);

struct DefaultToken;

impl Default for DefaultToken {
    fn default() -> Self {
        TRAIT_DEFAULT_CALLS.fetch_add(1, Ordering::SeqCst);
        Self
    }
}

#[derive(Builder)]
struct TraitDefault {
    #[builder(default)]
    token: DefaultToken,
}

#[test]
fn default_trait_is_only_called_when_the_field_is_omitted() {
    TRAIT_DEFAULT_CALLS.store(0, Ordering::SeqCst);
    let supplied = TraitDefault::builder().token(DefaultToken).build();
    assert_eq!(std::mem::size_of_val(&supplied.token), 0);
    assert_eq!(TRAIT_DEFAULT_CALLS.load(Ordering::SeqCst), 0);

    let omitted = TraitDefault::builder().build();
    assert_eq!(std::mem::size_of_val(&omitted.token), 0);
    assert_eq!(TRAIT_DEFAULT_CALLS.load(Ordering::SeqCst), 1);
}

static DEFAULT_ORDER: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());

fn ordered_default(name: &'static str, value: u8) -> u8 {
    DEFAULT_ORDER.lock().expect("order lock").push(name);
    value
}

#[derive(Builder)]
struct OrderedDefaults {
    #[builder(default = ordered_default("first", 1))]
    first: u8,
    #[builder(default = ordered_default("second", 2))]
    second: u8,
}

#[test]
fn omitted_defaults_execute_in_declaration_order() {
    DEFAULT_ORDER.lock().expect("order lock").clear();
    let value = OrderedDefaults::builder().build();
    assert_eq!((value.first, value.second), (1, 2));
    assert_eq!(
        *DEFAULT_ORDER.lock().expect("order lock"),
        ["first", "second"]
    );

    DEFAULT_ORDER.lock().expect("order lock").clear();
    let value = OrderedDefaults::builder().first(9).build();
    assert_eq!((value.first, value.second), (9, 2));
    assert_eq!(*DEFAULT_ORDER.lock().expect("order lock"), ["second"]);
}

static SOME_DEFAULT_CALLS: AtomicUsize = AtomicUsize::new(0);

fn default_tag() -> String {
    SOME_DEFAULT_CALLS.fetch_add(1, Ordering::SeqCst);
    String::from("fallback")
}

#[derive(Builder)]
struct OptionalDefault {
    #[builder(default = Some(default_tag()), into)]
    tag: Option<String>,
}

#[test]
fn explicit_none_is_distinct_from_omission() {
    SOME_DEFAULT_CALLS.store(0, Ordering::SeqCst);
    let explicit_none = OptionalDefault::builder().maybe_tag(None).build();
    assert!(explicit_none.tag.is_none());
    assert_eq!(SOME_DEFAULT_CALLS.load(Ordering::SeqCst), 0);

    let supplied = OptionalDefault::builder().tag("selected").build();
    assert_eq!(supplied.tag.as_deref(), Some("selected"));
    assert_eq!(SOME_DEFAULT_CALLS.load(Ordering::SeqCst), 0);

    let omitted = OptionalDefault::builder().build();
    assert_eq!(omitted.tag.as_deref(), Some("fallback"));
    assert_eq!(SOME_DEFAULT_CALLS.load(Ordering::SeqCst), 1);
}
