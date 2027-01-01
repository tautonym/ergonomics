use super::support::ready;

#[ergonomics::builder]
fn values(start: impl Into<u16>) -> impl Iterator<Item = u16> {
    let start = start.into();
    [start, start + 1].into_iter()
}

#[ergonomics::builder]
async fn values_after(ready: impl std::future::Future<Output = u8>) -> impl Iterator<Item = u16> {
    let start = u16::from(ready.await);
    [start, start + 1].into_iter()
}

#[ergonomics::builder]
fn pair<T>(first: impl Into<T>, second: impl Into<T>) -> Option<(T, T)> {
    Some((first.into(), second.into()))
}

#[test]
fn opaque_outputs_support_anonymous_input_types() {
    assert_eq!(
        values_builder().start(7_u8).call().collect::<Vec<_>>(),
        [7, 8]
    );
}

#[test]
fn async_opaque_outputs_keep_the_authored_item_type() {
    let result = ready(
        values_after_builder()
            .ready(std::future::ready(3_u8))
            .call(),
    );
    assert_eq!(result.collect::<Vec<_>>(), [3, 4]);
}

#[test]
fn independent_anonymous_inputs_share_only_authored_output_constraints() {
    assert_eq!(
        pair_builder::<String>()
            .second(String::from("two"))
            .first("one")
            .call(),
        Some((String::from("one"), String::from("two")))
    );
}
