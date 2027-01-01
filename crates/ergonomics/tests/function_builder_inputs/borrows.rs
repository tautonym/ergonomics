use std::fmt::Display;

#[ergonomics::builder]
fn lookup<'data>(value: &'data str, name: impl AsRef<str>) -> Option<&'data str> {
    (name.as_ref() == value).then_some(value)
}

#[ergonomics::builder]
fn gather<'text>(values: impl Iterator<Item = &'text str> + 'text) -> Vec<&'text str> {
    values.collect()
}

#[ergonomics::builder]
fn display(value: impl Display) -> String {
    value.to_string()
}

#[ergonomics::builder]
fn mutate(change: impl FnOnce()) {
    change();
}

#[ergonomics::builder]
fn size<'value>(value: impl AsRef<str> + Send + 'value) -> usize {
    value.as_ref().len()
}

#[test]
fn returned_borrow_does_not_retain_unrelated_anonymous_input() {
    let text = String::from("events");
    let name = String::from("events");
    let result = lookup_builder()
        .name(&name)
        .value(text.as_str())
        .call()
        .unwrap();
    drop(name);
    assert!(std::ptr::eq(result, text.as_str()));
}

#[test]
fn named_input_lifetimes_support_borrowed_iterator_items() {
    let values = [String::from("one"), String::from("two")];
    let output = gather_builder()
        .values(values.iter().map(String::as_str))
        .call();
    assert!(std::ptr::eq(output[0], values[0].as_str()));
    assert!(std::ptr::eq(output[1], values[1].as_str()));
}

#[test]
fn borrowed_trait_objects_and_multiple_bounds_are_supported() {
    let value = 17_u8;
    let borrowed: &dyn Display = &value;
    assert_eq!(display_builder().value(borrowed).call(), "17");
    let text = String::from("events");
    assert_eq!(size_builder().value(&text).call(), 6);
}

#[test]
fn captured_exclusive_borrow_is_released_after_call() {
    let mut count = 0;
    mutate_builder().change(|| count += 1).call();
    count += 2;
    assert_eq!(count, 3);
}
