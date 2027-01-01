//! Raw names and ordinary field borrowing remain usable in edition 2024.

#![deny(warnings)]
#![forbid(unsafe_code)]

#[derive(ergonomics::Clone, ergonomics::Copy)]
struct State<'a, T: ?Sized, const N: usize> {
    r#type: &'a T,
    bytes: [u8; N],
}

#[derive(ergonomics::Clone, ergonomics::Copy)]
pub struct Event<'a, T: ?Sized, const N: usize> {
    r#struct: State<'a, T, N>,
}

#[ergonomics::forward(fields = r#struct, copy)]
impl<'a, T: ?Sized, const N: usize> Event<'a, T, N> {
    pub const fn r#type(self) -> &'a T;
}

#[ergonomics::forward(fields = r#struct, borrow)]
impl<'a, T: ?Sized, const N: usize> Event<'a, T, N> {
    pub const fn bytes(&self) -> &[u8];
}

const EVENT: Event<'static, str, 3> = Event {
    r#struct: State {
        r#type: "ready",
        bytes: [13, 21, 34],
    },
};

pub const OBSERVED: (&str, &[u8]) = (EVENT.r#type(), EVENT.bytes());
const _: () = assert!(OBSERVED.1.len() == 3);
