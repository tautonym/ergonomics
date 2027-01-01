use super::Token;

#[derive(ergonomics::Builder)]
struct RawInput<__ErgonomicsSlot0> {
    r#type: __ErgonomicsSlot0,
    required_private: u8,
}

#[test]
fn raw_setters_and_fresh_slot_names_remain_usable() {
    let input = RawInput::builder()
        .required_private(7)
        .r#type(Token(vec![8, 9]))
        .build();
    assert_eq!(input.r#type.0, [8, 9]);
    assert_eq!(input.required_private, 7);
}

#[ergonomics::builder]
fn transform<T, F, R>(input: T, handler: F) -> R
where
    F: FnOnce(T) -> R,
{
    handler(input)
}

#[test]
fn a_required_generic_handler_keeps_inference_and_can_consume_nonclone_captures() {
    let suffix = Token(vec![2, 3]);
    let result = transform_builder()
        .input(Token(vec![1]))
        .handler(move |mut value| {
            value.0.extend(suffix.0);
            value
        })
        .call();
    assert_eq!(result.0, [1, 2, 3]);
}

trait PreviewBuild {
    fn build(self) -> &'static str;
}

impl<T, State> PreviewBuild for RawInputBuilder<T, State> {
    fn build(self) -> &'static str {
        "record preview"
    }
}

trait PreviewCall {
    fn call(self) -> &'static str;
}

impl<T, F, R, State> PreviewCall for TransformBuilder<T, F, R, State>
where
    F: FnOnce(T) -> R,
{
    fn call(self) -> &'static str {
        "call preview"
    }
}

#[test]
fn extension_trait_finalizers_remain_explicitly_callable_with_ufcs() {
    assert_eq!(
        PreviewBuild::build(RawInput::<Token>::builder()),
        "record preview",
    );
    assert_eq!(
        PreviewCall::call(transform_builder::<u8, fn(u8) -> u8, u8>()),
        "call preview",
    );
}
