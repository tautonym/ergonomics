use std::fmt::Display;

#[ergonomics::builder]
fn convert<T>(value: impl Into<T>) -> T {
    value.into()
}

#[ergonomics::builder]
fn repeat<T, const N: usize>(value: impl Into<T>) -> (T, [usize; N]) {
    (value.into(), [N; N])
}

#[ergonomics::builder]
fn render(values: impl Iterator<Item: Display>) -> String {
    values.map(|value| value.to_string()).collect()
}

trait Policy {
    type Item;
}

struct Small;
impl Policy for Small {
    type Item = u16;
}

#[ergonomics::builder]
fn select<P: Policy>(value: impl Into<P::Item>) -> P::Item {
    value.into()
}

#[test]
fn only_authored_type_parameters_appear_on_the_entry() {
    assert_eq!(convert_builder::<u16>().value(7_u8).call(), 7);
    let inferred: String = convert_builder().value("inferred").call();
    assert_eq!(inferred, "inferred");
    assert_eq!(convert::<u16>(9_u8), 9);
}

#[test]
fn named_type_and_const_arguments_exclude_anonymous_inputs() {
    assert_eq!(repeat_builder::<u16, 2>().value(7_u8).call(), (7, [2, 2]));
    let inferred: (String, [usize; 3]) = repeat_builder().value("text").call();
    assert_eq!(inferred, ("text".into(), [3, 3, 3]));
}

#[test]
fn associated_type_constraints_are_retained() {
    assert_eq!(render_builder().values([1, 2, 3].into_iter()).call(), "123");
    assert_eq!(select_builder::<Small>().value(7_u8).call(), 7);
}

#[ergonomics::builder]
fn r#match<__ErgonomicsInput0>(
    value: __ErgonomicsInput0,
    r#type: impl FnOnce(__ErgonomicsInput0) -> usize,
) -> usize {
    r#type(value)
}

#[test]
fn raw_names_and_generated_name_collisions_keep_the_authored_types() {
    assert_eq!(
        match_builder::<String>()
            .r#type(|value| value.len())
            .value("events".into())
            .call(),
        6
    );
}
