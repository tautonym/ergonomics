use super::support::ready;

struct Sequence;

#[ergonomics::builder]
impl Sequence {
    #[builder]
    fn values(&self, start: impl Into<u16>) -> impl Iterator<Item = u16> {
        let start = start.into();
        [start, start + 1].into_iter()
    }

    #[builder]
    async fn values_after(
        &self,
        ready: impl std::future::Future<Output = u8>,
    ) -> impl Iterator<Item = u16> {
        let start = u16::from(ready.await);
        [start, start + 1].into_iter()
    }

    #[builder]
    fn pair<T>(&self, first: impl Into<T>, second: impl Into<T>) -> Option<(T, T)> {
        Some((first.into(), second.into()))
    }
}

#[test]
fn ordinary_opaque_results_support_anonymous_input_types() {
    assert_eq!(
        Sequence
            .values_builder()
            .start(7_u8)
            .call()
            .collect::<Vec<_>>(),
        [7, 8]
    );
}

#[test]
fn async_opaque_results_retain_the_authored_item_type() {
    let result = ready(
        Sequence
            .values_after_builder()
            .ready(std::future::ready(3_u8))
            .call(),
    );
    assert_eq!(result.collect::<Vec<_>>(), [3, 4]);
}

#[test]
fn distinct_anonymous_inputs_share_only_the_authored_output_constraint() {
    let output = Sequence
        .pair_builder::<String>()
        .second(String::from("two"))
        .first("one")
        .call();
    assert_eq!(output, Some((String::from("one"), String::from("two"))));
}
