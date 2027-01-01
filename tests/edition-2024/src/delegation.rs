//! Selected method calls keep native signatures without an implicit prelude.
#![no_implicit_prelude]
#![deny(warnings)]
#![forbid(unsafe_code)]

extern crate core;
extern crate ergonomics;

macro_rules! word {
    () => {
        core::primitive::u16
    };
}

pub struct Inner {
    value: word!(),
}
impl Inner {
    pub const fn value(&self) -> word!() {
        self.value
    }
    pub fn set(&mut self, value: impl core::convert::Into<word!()>) {
        self.value = core::convert::Into::into(value);
    }
    pub fn repeat<T: core::default::Default, const N: core::primitive::usize>(&self) -> [T; N] {
        core::array::from_fn(|_| core::default::Default::default())
    }
    pub async fn finished(&self) -> word!() {
        core::future::ready(self.value).await
    }
    pub fn values<'a>(&'a self) -> impl core::iter::Iterator<Item = &'a word!()> + use<'a> {
        core::iter::once(&self.value)
    }
}

pub struct Handle {
    inner: Inner,
}
#[ergonomics::delegate(to = inner)]
impl Handle {
    #[delegate(method = value)]
    pub const fn r#gen(&self) -> word!();
    pub fn set(&mut self, mut value: impl core::convert::Into<word!()>);
    pub fn repeat<T, const N: core::primitive::usize>(&self) -> [T; N]
    where
        T: core::default::Default;
    pub async fn finished(&self) -> word!();
    pub fn values<'a>(&'a self) -> impl core::iter::Iterator<Item = &'a word!()> + use<'a>;
}

const INITIAL: word!() = Handle {
    inner: Inner { value: 3 },
}
.r#gen();

pub fn exercise() -> core::primitive::bool {
    let mut value = Handle {
        inner: Inner { value: INITIAL },
    };
    value.set(9_u8);
    INITIAL == 3
        && value.r#gen() == 9
        && value.repeat::<core::primitive::u8, 2>() == [0; 2]
        && core::iter::Iterator::next(&mut value.values()) == core::option::Option::Some(&9)
}

pub async fn exercise_async() -> core::primitive::bool {
    Handle {
        inner: Inner { value: 11 },
    }
    .finished()
    .await
        == 11
}
