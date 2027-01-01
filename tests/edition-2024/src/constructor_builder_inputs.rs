//! Anonymous constructor inputs without allocation or the implicit prelude.
#![no_implicit_prelude]
#![deny(warnings)]
#![forbid(unsafe_code)]

extern crate core;
extern crate ergonomics;

pub struct Option;
pub struct Into;
pub struct Set;
pub struct Missing;

pub struct Batch<T, const N: core::primitive::usize> {
    pub values: [T; N],
    pub score: core::primitive::usize,
}

#[ergonomics::builder]
impl<T, const N: core::primitive::usize> Batch<T, N> {
    #[builder]
    pub fn new(
        values: impl core::convert::Into<[T; N]>,
        mut measure: impl core::ops::FnMut(&T) -> core::primitive::usize,
        #[builder(default = 3)] limit: core::primitive::usize,
    ) -> Self {
        let values = core::convert::Into::into(values);
        let mut score = 0;
        let iterator = core::iter::IntoIterator::into_iter(&values);
        for value in core::iter::Iterator::take(iterator, limit) {
            score += measure(value);
        }
        Self { values, score }
    }
}

pub struct View<'input>(pub &'input core::primitive::str);

#[ergonomics::builder]
impl<'input> View<'input> {
    #[builder]
    pub fn new(
        value: impl core::convert::Into<&'input core::primitive::str>,
        select: impl for<'item> core::ops::Fn(
            &'item core::primitive::str,
        ) -> &'item core::primitive::str,
    ) -> Self {
        Self(select(core::convert::Into::into(value)))
    }
}

pub struct Count(pub core::primitive::usize);

#[ergonomics::builder]
impl Count {
    #[builder]
    pub fn new(values: impl core::iter::IntoIterator<Item = core::primitive::u8>) -> Self {
        let mut total = 0;
        for value in core::iter::IntoIterator::into_iter(values) {
            total +=
                <core::primitive::usize as core::convert::From<core::primitive::u8>>::from(value);
        }
        Self(total)
    }
}

pub struct Checked(pub core::primitive::u16);

#[ergonomics::builder]
impl Checked {
    #[builder]
    pub fn new(
        value: impl core::convert::Into<core::primitive::u16>,
    ) -> core::result::Result<Self, impl core::fmt::Display> {
        let value = core::convert::Into::into(value);
        if value == 0 {
            core::result::Result::Err("zero")
        } else {
            core::result::Result::Ok(Self(value))
        }
    }
}

pub fn exercise() -> core::primitive::bool {
    let batch = Batch::<core::primitive::u8, 2>::builder()
        .measure(|value| {
            <core::primitive::usize as core::convert::From<core::primitive::u8>>::from(*value)
        })
        .values([1, 2])
        .build();
    let view = View::builder().select(|text| text).value("events").build();
    let count = Count::builder().values([1_u8, 2, 3]).build();
    let checked = Checked::builder().value(7_u8).build();
    let valid = match checked {
        core::result::Result::Ok(value) => value.0 == 7,
        core::result::Result::Err(_) => false,
    };
    batch.values == [1, 2] && batch.score == 3 && view.0 == "events" && count.0 == 6 && valid
}
