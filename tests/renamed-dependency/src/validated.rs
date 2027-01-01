//! Checked output is independent from the facade package name and prelude.

#![no_implicit_prelude]
#![deny(warnings)]
#![forbid(unsafe_code)]

extern crate core;
extern crate ease;

pub struct Result;
pub struct Option;
pub struct Some;
pub struct None;
pub struct Ok;
pub struct Err;

fn increment(value: core::primitive::u8) -> core::primitive::u8 {
    value.saturating_add(1)
}

fn check(value: &core::primitive::u8) -> core::result::Result<(), ()> {
    if *value == 255 {
        core::result::Result::Err(())
    } else {
        core::result::Result::Ok(())
    }
}

#[derive(ease::Validated, ease::Value)]
#[validated(normalize(increment), validate(check), error = (), into)]
#[value(into_inner)]
pub struct Byte(core::primitive::u8);

pub fn exercise() -> core::result::Result<core::primitive::u8, ByteRejection> {
    let value = Byte::new(7_u8)?;
    core::result::Result::Ok(value.into_inner())
}

pub fn recover(rejection: ByteRejection) -> (core::primitive::u8, ()) {
    let _: &core::primitive::u8 = rejection.value();
    let _: &() = rejection.error();
    rejection.into_parts()
}
