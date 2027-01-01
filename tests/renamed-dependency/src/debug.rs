//! The facade may be renamed and the implicit prelude disabled.

#![no_implicit_prelude]
#![deny(warnings)]
#![forbid(unsafe_code)]

extern crate core;
extern crate ease;

pub struct Opaque;

#[derive(ease::Debug)]
#[debug(explicit)]
pub enum Event<T> {
    Some {
        #[debug(redact)]
        value: T,
        #[debug(show)]
        r#type: u8,
    },
    None,
    Err(#[debug(redact = "[credential]")] T),
}

#[derive(ease::Debug)]
pub struct Secret<T: ?core::marker::Sized>(#[debug(redact)] pub T);

pub fn write(writer: &mut impl core::fmt::Write) -> core::fmt::Result {
    let event = Event::Some {
        value: Opaque,
        r#type: 7,
    };
    let owned = Secret([Opaque, Opaque]);
    let secret: &Secret<[Opaque]> = &owned;
    core::write!(writer, "{event:?}; {secret:#?}")
}

trait PrivatePolicy: core::fmt::Debug {}
impl PrivatePolicy for u8 {}

#[derive(ease::Debug)]
#[debug(bound(T: PrivatePolicy))]
struct BoundOverride<T>(T);

pub fn write_override(writer: &mut impl core::fmt::Write) -> core::fmt::Result {
    let value = BoundOverride(7_u8);
    core::write!(writer, "{value:?}: {}", value.0)
}
