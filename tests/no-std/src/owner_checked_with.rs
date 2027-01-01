//! Owner-dependent validation with no implicit prelude or standard library.

#![no_implicit_prelude]
#![deny(warnings)]
#![forbid(unsafe_code)]

extern crate core;
extern crate ergonomics;

pub trait BytePolicy<'a, const N: core::primitive::usize> {
    fn check(
        &self,
        bytes: &[core::primitive::u8; N],
    ) -> core::result::Result<(), &'a core::primitive::str>;
}

#[derive(ergonomics::With)]
pub struct Options<'a, const N: core::primitive::usize> {
    #[with(some, into, validate_with_owner = Self::count_valid, error = &'a core::primitive::str)]
    count: core::option::Option<core::primitive::u16>,
    #[with(validate_with_owner = <Self as BytePolicy<'a, N>>::check, error = &'a core::primitive::str)]
    bytes: [core::primitive::u8; N],
    maximum: core::primitive::u16,
    reason: &'a core::primitive::str,
    label: &'a core::primitive::str,
}

impl<'a, const N: core::primitive::usize> Options<'a, N> {
    fn count_valid(
        &self,
        candidate: &core::primitive::u16,
    ) -> core::result::Result<(), &'a core::primitive::str> {
        if *candidate <= self.maximum {
            core::result::Result::Ok(())
        } else {
            core::result::Result::Err(self.reason)
        }
    }
}

impl<'a, const N: core::primitive::usize> BytePolicy<'a, N> for Options<'a, N> {
    fn check(
        &self,
        bytes: &[core::primitive::u8; N],
    ) -> core::result::Result<(), &'a core::primitive::str> {
        if core::iter::Iterator::all(&mut bytes.iter(), |byte| {
            <core::primitive::u16 as core::convert::From<core::primitive::u8>>::from(*byte)
                <= self.maximum
        }) {
            core::result::Result::Ok(())
        } else {
            core::result::Result::Err(self.reason)
        }
    }
}

pub fn exercise(
    reason: &core::primitive::str,
) -> core::result::Result<core::primitive::bool, &core::primitive::str> {
    let value = Options {
        count: core::option::Option::None,
        bytes: [1; 3],
        maximum: 8,
        reason,
        label: "retained",
    }
    .with_count(7_u8)?
    .with_bytes([2; 3])?;
    let accepted = value.count == core::option::Option::Some(7)
        && value.bytes == [2; 3]
        && value.label == "retained";
    let core::result::Result::Err(error) = value.with_count(9_u8) else {
        return core::result::Result::Ok(false);
    };
    core::result::Result::Ok(accepted && core::ptr::eq(error, reason))
}
