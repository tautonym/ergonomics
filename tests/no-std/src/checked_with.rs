//! Checked replacement works without an implicit prelude or standard library.

#![no_implicit_prelude]
#![deny(warnings)]
#![forbid(unsafe_code)]

extern crate core;
extern crate ergonomics;

pub struct Failure;

fn value(candidate: &core::primitive::u16) -> core::result::Result<(), Failure> {
    if *candidate == 0 {
        core::result::Result::Err(Failure)
    } else {
        core::result::Result::Ok(())
    }
}

pub trait BytePolicy<const N: core::primitive::usize> {
    fn check(bytes: &[core::primitive::u8; N]) -> core::result::Result<(), Failure>;
}

#[derive(ergonomics::With)]
pub struct Options<'a, const N: core::primitive::usize> {
    #[with(some, into, validate = value, error = Failure)]
    count: core::option::Option<core::primitive::u16>,
    #[with(validate = <Self as BytePolicy<N>>::check, error = Failure)]
    bytes: [core::primitive::u8; N],
    label: &'a core::primitive::str,
}

impl<const N: core::primitive::usize> BytePolicy<N> for Options<'_, N> {
    fn check(bytes: &[core::primitive::u8; N]) -> core::result::Result<(), Failure> {
        if core::iter::Iterator::all(&mut bytes.iter(), |byte| *byte != 0) {
            core::result::Result::Ok(())
        } else {
            core::result::Result::Err(Failure)
        }
    }
}

pub fn exercise() -> core::result::Result<core::primitive::bool, Failure> {
    let value = Options {
        count: core::option::Option::None,
        bytes: [1; 3],
        label: "retained",
    }
    .with_count(7_u8)?
    .with_bytes([2; 3])?;
    core::result::Result::Ok(
        value.count == core::option::Option::Some(7)
            && value.bytes == [2; 3]
            && value.label == "retained"
            && core::matches!(value.with_count(0_u8), core::result::Result::Err(Failure)),
    )
}
