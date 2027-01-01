//! Enum matching and explicit bounds remain valid in Rust 2024.

#![deny(warnings)]
#![forbid(unsafe_code)]

pub struct Opaque;

#[derive(ergonomics::Debug)]
#[debug(explicit)]
pub enum Event<'a, T: ?Sized, const N: usize> {
    Named {
        #[debug(show)]
        r#type: &'a [u8; N],
        #[debug(redact)]
        context: &'a T,
    },
    Pair(#[debug(redact)] &'a T, #[debug(show)] u8),
    Ready,
}

pub fn write(writer: &mut impl core::fmt::Write) -> core::fmt::Result {
    let bytes = [1, 2];
    let opaque = [Opaque, Opaque];
    let event: Event<'_, [Opaque], 2> = Event::Named {
        r#type: &bytes,
        context: &opaque,
    };
    write!(writer, "{event:?}; {event:#?}")
}

trait PrivatePolicy: core::fmt::Debug {}
impl PrivatePolicy for u8 {}

#[derive(ergonomics::Debug)]
#[debug(bound(T: PrivatePolicy))]
struct BoundOverride<T>(T);

pub fn write_override(writer: &mut impl core::fmt::Write) -> core::fmt::Result {
    let value = BoundOverride(7_u8);
    write!(writer, "{value:?}: {}", value.0)
}
