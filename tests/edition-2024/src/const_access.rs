//! Const receiver selection remains ordinary Rust in edition 2024.

#[derive(ergonomics::Access, ergonomics::Clone, ergonomics::Copy)]
pub struct EventView<'a, T: ?Sized, const N: usize> {
    #[get(copy, const_fn, receiver = self, name = r#type)]
    kind: &'a T,
    #[get(const_fn)]
    bytes: [u8; N],
    #[get(copy, const_fn)]
    generation: u16,
}

pub const fn inspect<'a, T: ?Sized, const N: usize>(
    event: EventView<'a, T, N>,
) -> (&'a T, usize, u16) {
    (event.r#type(), event.bytes().len(), event.generation())
}

const EVENT: EventView<'static, str, 2> = EventView {
    kind: "ready",
    bytes: [5, 8],
    generation: 13,
};

pub const OBSERVED: (&str, usize, u16) = inspect(EVENT);
const _: () = assert!(OBSERVED.1 == 2 && OBSERVED.2 == 13);
