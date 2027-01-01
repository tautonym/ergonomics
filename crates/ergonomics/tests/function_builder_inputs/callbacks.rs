#[ergonomics::builder]
fn apply<T>(value: T, apply: impl FnOnce(T) -> String) -> String {
    apply(value)
}

#[ergonomics::builder]
fn map<T>(
    values: impl IntoIterator<Item = T>,
    mut convert: impl FnMut(T) -> String,
) -> Vec<String> {
    values.into_iter().map(&mut convert).collect()
}

#[ergonomics::builder]
fn project<'value>(
    value: &'value str,
    project: impl for<'item> Fn(&'item str) -> &'item str,
) -> &'value str {
    project(value)
}

#[ergonomics::builder]
fn count(measure: impl Fn(&str) -> usize) -> usize {
    measure("events")
}

#[test]
fn fn_once_parameters_are_inferred_before_the_value_setter() {
    let prefix = String::from("message-");
    let result = apply_builder::<u8>()
        .apply(move |value| prefix + &value.to_string())
        .value(7)
        .call();
    assert_eq!(result, "message-7");
}

#[test]
fn fn_mut_captures_and_iterator_inputs_remain_independent() {
    let mut visited = Vec::new();
    let output = map_builder::<u8>()
        .convert(|value| {
            visited.push(value);
            value.to_string()
        })
        .values([3, 1, 2])
        .call();
    assert_eq!(visited, [3, 1, 2]);
    assert_eq!(output, ["3", "1", "2"]);
}

#[test]
fn higher_ranked_callback_keeps_the_input_lifetime() {
    let text = String::from("events");
    let result = project_builder()
        .project(|text| text)
        .value(text.as_str())
        .call();
    assert!(std::ptr::eq(result, text.as_str()));
}

#[test]
fn callback_local_elision_supports_closures_and_function_pointers() {
    assert_eq!(count_builder().measure(|text| text.len()).call(), 6);
    assert_eq!(count_builder().measure(str::len).call(), 6);
}
