//! Lookup method generics and trait dispatch survive a missing implicit prelude.

#![no_implicit_prelude]
#![deny(warnings)]
#![forbid(unsafe_code)]

extern crate core;
extern crate ergonomics;

pub struct Result;
pub struct Option;
pub struct FnMut;
pub struct AsRef;

pub struct Raw<'a>(&'a core::cell::Cell<u8>);

impl Raw<'_> {
    pub fn as_ref(&self) -> &core::primitive::str {
        "inherent"
    }
}

impl core::convert::AsRef<core::primitive::str> for Raw<'_> {
    fn as_ref(&self) -> &core::primitive::str {
        self.0.set(self.0.get() + 1);
        "17"
    }
}

#[derive(ergonomics::Patch)]
#[patch(lookup(error = core::primitive::u8))]
pub struct Values<'a, T: ?core::marker::Sized, const N: core::primitive::usize> {
    pub context: &'a T,
    pub bytes: [core::primitive::u8; N],
    #[patch(key = "VALUE", parse = Self::read)]
    pub r#gen: core::primitive::u8,
}

impl<T: ?core::marker::Sized, const N: core::primitive::usize> Values<'_, T, N> {
    fn read(
        key: &'static core::primitive::str,
        text: &core::primitive::str,
    ) -> core::result::Result<core::primitive::u8, core::primitive::u8> {
        if key == "VALUE" && text == "17" {
            core::result::Result::Ok(17)
        } else {
            core::result::Result::Err(1)
        }
    }
}

pub fn exercise() -> core::primitive::bool {
    let calls = core::cell::Cell::new(0);
    let patch = match ValuesPatch::<core::primitive::str, 2>::try_from_lookup(|_| {
        core::result::Result::Ok(core::option::Option::Some(Raw(&calls)))
    }) {
        core::result::Result::Ok(patch) => patch,
        core::result::Result::Err(_) => return false,
    };
    let updated = patch.apply(Values {
        context: "kept",
        bytes: [3, 5],
        r#gen: 1,
    });
    calls.get() == 1 && updated.r#gen == 17 && updated.context == "kept" && updated.bytes == [3, 5]
}
