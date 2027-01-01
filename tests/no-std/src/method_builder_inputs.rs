//! Anonymous method inputs without implicit prelude or allocation requirements.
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

pub struct Ledger<'data, T: ?core::marker::Sized, const LIMIT: core::primitive::usize> {
    value: &'data T,
    count: core::primitive::usize,
}

#[ergonomics::builder]
impl<'data, T: ?core::marker::Sized, const LIMIT: core::primitive::usize> Ledger<'data, T, LIMIT> {
    pub fn new(value: &'data T) -> Self {
        Self { value, count: 0 }
    }

    #[builder]
    pub fn sum<U, const N: core::primitive::usize>(
        &mut self,
        values: impl core::iter::IntoIterator<Item = U>,
        mut measure: impl core::ops::FnMut(U) -> core::primitive::usize,
        #[builder(default = LIMIT)] limit: core::primitive::usize,
    ) -> (core::primitive::usize, [core::primitive::usize; N]) {
        for value in values {
            if self.count == limit {
                break;
            }
            self.count += measure(value);
        }
        (self.count, [LIMIT; N])
    }

    #[builder]
    pub fn inspect(
        &self,
        inspect: impl core::ops::FnOnce(&Self) -> core::primitive::usize,
    ) -> core::primitive::usize {
        inspect(self)
    }

    #[builder]
    pub fn convert<U>(&self, value: impl core::convert::Into<U>) -> U {
        core::convert::Into::into(value)
    }

    #[builder]
    pub fn select<'input>(
        &self,
        value: &'input core::primitive::str,
        select: impl for<'item> core::ops::Fn(
            &'item core::primitive::str,
        ) -> &'item core::primitive::str,
    ) -> &'input core::primitive::str {
        select(value)
    }

    #[builder]
    pub async fn resolve<U>(&self, value: impl core::future::Future<Output = U>) -> U {
        value.await
    }
}

pub fn exercise() -> core::primitive::bool {
    let bytes = [1_u8, 2, 3];
    let mut ledger = Ledger::<[core::primitive::u8], 3>::new(&bytes[..]);
    let result = ledger
        .sum_builder::<core::primitive::u8, 2>()
        .measure(|value| {
            <core::primitive::usize as core::convert::From<core::primitive::u8>>::from(value)
        })
        .values([1_u8, 2])
        .call();
    let inspected = ledger
        .inspect_builder()
        .inspect(|owner| owner.value.len())
        .call();
    let converted = ledger
        .convert_builder::<core::primitive::u16>()
        .value(7_u8)
        .call();
    let selected = ledger
        .select_builder()
        .select(|text| text)
        .value("events")
        .call();
    result == (3, [3, 3]) && inspected == 3 && converted == 7 && selected == "events"
}

pub async fn exercise_async() -> core::primitive::bool {
    let byte = 7_u8;
    let ledger = Ledger::<_, 1>::new(&byte);
    let value = ledger
        .resolve_builder::<core::primitive::u8>()
        .value(core::future::ready(9))
        .call()
        .await;
    value == 9
}
