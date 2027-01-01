struct Mapped<T>(T);

#[ergonomics::builder]
impl<T> Mapped<T> {
    #[builder]
    fn new(value: T, transform: impl FnOnce(T) -> T) -> Self {
        Self(transform(value))
    }
}

#[test]
fn fn_once_callbacks_consume_captured_values_once() {
    struct NoClone(String);
    let suffix = String::from("-ready");
    let mapped = Mapped::builder()
        .value(NoClone("event".into()))
        .transform(|mut value| {
            value.0 += &suffix;
            drop(suffix);
            value
        })
        .build();
    assert_eq!(mapped.0 .0, "event-ready");
}

struct Score(usize);

#[ergonomics::builder]
impl Score {
    #[builder]
    fn new(values: impl IntoIterator<Item = u8>, measure: impl FnMut(u8) -> usize) -> Self {
        Self(values.into_iter().map(measure).sum())
    }
}

#[test]
fn mutable_callback_inference_preserves_capture_effects_and_order() {
    let mut visited = Vec::new();
    let score = Score::builder()
        .measure(|value| {
            visited.push(value);
            usize::from(value)
        })
        .values([3, 1, 2])
        .build();
    assert_eq!(score.0, 6);
    assert_eq!(visited, [3, 1, 2]);
}

struct Total(usize);

#[ergonomics::builder]
impl Total {
    #[builder]
    fn new(values: impl Iterator<Item: Into<usize>>) -> Self {
        Self(values.map(Into::into).sum())
    }
}

#[test]
fn associated_type_constraints_are_retained_on_anonymous_inputs() {
    let total = Total::builder().values([1_u8, 2, 3].into_iter()).build();
    assert_eq!(total.0, 6);
}
