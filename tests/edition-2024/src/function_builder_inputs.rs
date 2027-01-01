//! Anonymous free-function inputs without allocation or the implicit prelude.
#![no_implicit_prelude]
#![deny(warnings)]
#![forbid(unsafe_code)]

extern crate core;
extern crate ergonomics;

pub struct Option;
pub struct Into;
pub struct Future;
pub struct Set;
pub struct Missing;

#[ergonomics::builder]
pub fn sum<T, const N: core::primitive::usize>(
    values: impl core::iter::IntoIterator<Item = T>,
    mut measure: impl core::ops::FnMut(T) -> core::primitive::usize,
    #[builder(default = 3)] limit: core::primitive::usize,
) -> (core::primitive::usize, [core::primitive::usize; N]) {
    let mut sum = 0;
    let iterator = core::iter::IntoIterator::into_iter(values);
    for value in core::iter::Iterator::take(iterator, limit) {
        sum += measure(value);
    }
    (sum, [N; N])
}

#[ergonomics::builder]
pub fn convert<T>(value: impl core::convert::Into<T>) -> T {
    core::convert::Into::into(value)
}

#[ergonomics::builder]
pub fn select<'input>(
    value: impl core::convert::Into<&'input core::primitive::str>,
    select: impl for<'item> core::ops::Fn(&'item core::primitive::str) -> &'item core::primitive::str,
) -> &'input core::primitive::str {
    select(core::convert::Into::into(value))
}

#[ergonomics::builder]
pub async fn resolve<T>(value: impl core::future::Future<Output = T>) -> T {
    value.await
}

#[ergonomics::builder]
pub fn values(
    start: impl core::convert::Into<core::primitive::u16>,
) -> impl core::iter::Iterator<Item = core::primitive::u16> {
    let start = core::convert::Into::into(start);
    core::iter::IntoIterator::into_iter([start, start + 1])
}

pub fn exercise() -> core::primitive::bool {
    let result = sum_builder::<core::primitive::u8, 2>()
        .measure(|value| {
            <core::primitive::usize as core::convert::From<core::primitive::u8>>::from(value)
        })
        .values([1_u8, 2])
        .call();
    let converted = convert_builder::<core::primitive::u16>().value(7_u8).call();
    let selected = select_builder().select(|text| text).value("events").call();
    let count = core::iter::Iterator::count(values_builder().start(1_u8).call());
    result == (3, [2, 2]) && converted == 7 && selected == "events" && count == 2
}

pub async fn exercise_async() -> core::primitive::bool {
    let value = resolve_builder::<core::primitive::u8>()
        .value(core::future::ready(9))
        .call()
        .await;
    value == 9
}
