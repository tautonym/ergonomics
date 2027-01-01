use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};

#[ergonomics::builder]
fn append_text<'a, 'b>(
    target: &'a mut String,
    suffix: &'b str,
    #[builder(default = 1)] times: u8,
) -> &'a str {
    for _ in 0..times {
        target.push_str(suffix);
    }
    target.as_str()
}

#[test]
fn borrowed_inputs_and_borrowed_outputs_keep_their_lifetimes() {
    let mut text = String::from("a");
    let suffix = String::from("b");
    let output = append_text_builder()
        .suffix(suffix.as_str())
        .target(&mut text)
        .times(2)
        .call();
    assert_eq!(output, "abb");
    text.push('c');
    assert_eq!(text, "abbc");
}

#[ergonomics::builder]
fn inspect_array<T, const N: usize>(value: T, bytes: [u8; N]) -> (T, usize, u8)
where
    T: AsRef<str>,
{
    let first = bytes.first().copied().unwrap_or_default();
    (value, N, first)
}

#[test]
fn type_and_const_generics_can_be_inferred_from_named_inputs() {
    let result = inspect_array_builder()
        .bytes([8, 9, 10])
        .value(String::from("owned"))
        .call();
    assert_eq!(result, (String::from("owned"), 3, 8));
}

#[ergonomics::builder]
fn default_value<T>(#[builder(default)] value: T) -> T {
    value
}

#[test]
fn supplying_a_generic_defaulted_input_does_not_require_default() {
    struct NoDefault(u8);
    let result = default_value_builder().value(NoDefault(7)).call();
    assert_eq!(result.0, 7);
    assert_eq!(default_value_builder::<u32>().call(), 0);
}

#[ergonomics::builder]
fn make_value<T>() -> T
where
    T: Default,
{
    T::default()
}

#[ergonomics::builder]
fn constant_value<const N: usize>() -> usize {
    N
}

static EMPTY_CALLS: AtomicUsize = AtomicUsize::new(0);

#[ergonomics::builder]
fn mark_call() {
    EMPTY_CALLS.fetch_add(1, Ordering::SeqCst);
}

#[test]
fn zero_inputs_unit_outputs_and_return_only_generics_are_supported() {
    assert_eq!(make_value_builder::<String>().call(), "");
    assert_eq!(constant_value_builder::<42>().call(), 42);
    EMPTY_CALLS.store(0, Ordering::SeqCst);
    let call = mark_call_builder();
    assert_eq!(EMPTY_CALLS.load(Ordering::SeqCst), 0);
    call.call();
    assert_eq!(EMPTY_CALLS.load(Ordering::SeqCst), 1);
}

#[ergonomics::builder]
fn permanent_label<'a>() -> &'a str {
    "ready"
}

#[test]
fn a_return_only_lifetime_is_retained_on_the_builder_type() {
    let builder: PermanentLabelBuilder<'_> = permanent_label_builder();
    assert_eq!(builder.call(), "ready");
}

#[ergonomics::builder]
fn local_label(value: Rc<String>) -> Rc<String> {
    value
}

#[test]
fn an_empty_builder_does_not_inherit_auto_traits_from_unsupplied_inputs() {
    fn assert_send<T: Send>(_: &T) {}
    let builder = local_label_builder();
    assert_send(&builder);
    let value = Rc::new(String::from("thread local"));
    let output = builder.value(Rc::clone(&value)).call();
    assert!(Rc::ptr_eq(&value, &output));
    assert_eq!(Rc::strong_count(&value), 2);
}

#[ergonomics::builder]
fn borrowed_length<'a, T>(value: &'a T) -> usize
where
    T: ?Sized + AsRef<str>,
{
    value.as_ref().len()
}

#[test]
fn borrowed_inputs_can_point_to_unsized_types() {
    let text = String::from("hello");
    let value: &dyn AsRef<str> = &text;
    assert_eq!(borrowed_length_builder().value(value).call(), 5);
}

#[ergonomics::builder]
fn transform_text<'a>(text: &'a str, transform: fn(&str) -> &str) -> &'a str {
    transform(text)
}

#[ergonomics::builder]
fn text_measurer() -> impl Fn(&str) -> usize {
    str::len
}

#[test]
fn lifetime_elision_inside_callable_signatures_keeps_its_local_scope() {
    let text = String::from("  audit  ");
    let result = transform_text_builder()
        .transform(str::trim)
        .text(text.as_str())
        .call();
    assert_eq!(result, "audit");
    let measure = text_measurer_builder().call();
    assert_eq!(measure(result), 5);
}
