struct Processor;

#[ergonomics::builder]
impl Processor {
    #[builder]
    fn apply<T>(&self, value: T, apply: impl FnOnce(T) -> String) -> String {
        apply(value)
    }

    #[builder]
    fn map<T>(
        &self,
        values: impl IntoIterator<Item = T>,
        mut convert: impl FnMut(T) -> String,
    ) -> Vec<String> {
        values.into_iter().map(&mut convert).collect()
    }

    #[builder]
    fn project<'value>(
        &self,
        value: &'value str,
        project: impl for<'item> Fn(&'item str) -> &'item str,
    ) -> &'value str {
        project(value)
    }

    #[builder]
    fn count(&self, measure: impl Fn(&str) -> usize) -> usize {
        measure("events")
    }
}

#[test]
fn unannotated_fn_once_parameters_are_inferred_from_the_authored_bound() {
    let prefix = String::from("message-");
    let result = Processor
        .apply_builder::<u8>()
        .apply(move |value| prefix + &value.to_string())
        .value(7)
        .call();
    assert_eq!(result, "message-7");
}

#[test]
fn fn_mut_capture_and_iterator_inputs_stay_independent() {
    let mut visited = Vec::new();
    let values = Processor
        .map_builder::<u8>()
        .convert(|value| {
            visited.push(value);
            value.to_string()
        })
        .values([3, 1, 2])
        .call();
    assert_eq!(visited, [3, 1, 2]);
    assert_eq!(values, ["3", "1", "2"]);
}

#[test]
fn higher_ranked_callback_preserves_the_input_borrow() {
    let text = String::from("events");
    let projected = Processor
        .project_builder()
        .project(|text| text)
        .value(text.as_str())
        .call();
    assert!(std::ptr::eq(projected, text.as_str()));
}

#[test]
fn callback_local_elision_works_for_closures_and_function_pointers() {
    assert_eq!(
        Processor.count_builder().measure(|text| text.len()).call(),
        6
    );
    assert_eq!(Processor.count_builder().measure(str::len).call(), 6);
}
