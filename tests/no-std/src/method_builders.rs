//! Receiver-aware builders without implicit prelude or standard-library paths.
#![no_implicit_prelude]
#![deny(warnings)]
#![forbid(unsafe_code)]

extern crate core;
extern crate ergonomics;

pub struct Buffer<'data, T: ?core::marker::Sized, const N: core::primitive::usize> {
    value: &'data T,
    total: core::primitive::usize,
}

#[ergonomics::builder]
impl<'data, T: ?core::marker::Sized, const N: core::primitive::usize> Buffer<'data, T, N> {
    pub fn new(value: &'data T) -> Self {
        Self { value, total: 0 }
    }

    #[builder]
    pub fn read(&self) -> &T {
        self.value
    }

    #[builder]
    pub fn add(
        &mut self,
        #[builder(default = N)] amount: core::primitive::usize,
    ) -> core::primitive::usize {
        self.total += amount;
        self.total
    }

    #[builder]
    pub fn r#gen<U: core::default::Default, const M: core::primitive::usize>(&self) -> [U; M] {
        core::array::from_fn(|_| core::default::Default::default())
    }

    #[builder]
    pub fn defaulted<U>(&self, #[builder(default)] value: U) -> U {
        value
    }

    #[builder]
    pub fn selected<'a>(
        &self,
        value: &'a T,
        tag: core::option::Option<core::primitive::u8>,
    ) -> core::option::Option<&'a T> {
        match tag {
            core::option::Option::Some(_) => core::option::Option::Some(value),
            core::option::Option::None => core::option::Option::None,
        }
    }

    #[builder]
    pub fn into_value(self) -> &'data T {
        self.value
    }

    #[builder]
    pub async fn async_value(&self) -> &T {
        core::future::ready(()).await;
        self.value
    }
}

pub fn exercise() -> core::primitive::bool {
    let bytes = [1_u8, 2, 3];
    let mut buffer = Buffer::<[core::primitive::u8], 2>::new(&bytes[..]);
    let initial = buffer.add_builder().call();
    let next = buffer.add_builder().amount(3).call();
    let repeated = buffer.gen_builder::<core::primitive::u16, 2>().call();
    let defaulted: core::primitive::u8 = buffer.defaulted_builder().call();
    let chosen = buffer.selected_builder().tag(1).value(&bytes[..]).call();
    let omitted = buffer.selected_builder().value(&bytes[..]).call();
    let shared = buffer.read_builder().call() == &bytes[..];
    initial == 2
        && next == 5
        && repeated == [0; 2]
        && defaulted == 0
        && chosen == core::option::Option::Some(&bytes[..])
        && omitted == core::option::Option::None
        && shared
        && buffer.into_value_builder().call() == &bytes[..]
}

pub async fn exercise_async() -> core::primitive::bool {
    let value = 7_u8;
    let buffer = Buffer::<_, 1>::new(&value);
    *buffer.async_value_builder().call().await == 7
}
