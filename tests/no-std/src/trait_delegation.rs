//! Trait implementation signatures keep their scope without an implicit prelude.
#![no_implicit_prelude]
#![deny(warnings)]
#![forbid(unsafe_code)]

extern crate core;
extern crate ergonomics;

pub trait Catalog<T: ?core::marker::Sized> {
    type View<'a>
    where
        Self: 'a,
        T: 'a;
    const KIND: core::primitive::u8;
    fn value(&self) -> Self::View<'_>;
    fn repeat<U: core::default::Default, const N: core::primitive::usize>(&self) -> [U; N];
    fn kind(&self) -> core::primitive::u8 {
        Self::KIND
    }
}

pub struct Component<'a, T: ?core::marker::Sized> {
    value: &'a T,
}

impl<T: ?core::marker::Sized> Component<'_, T> {
    pub fn value(&self) -> &T {
        self.value
    }
    pub fn repeat<U: core::default::Default, const N: core::primitive::usize>(&self) -> [U; N] {
        core::array::from_fn(|_| core::default::Default::default())
    }
    pub async fn ready(&self) -> core::primitive::u8 {
        core::future::ready(7).await
    }
}

pub struct Handle<'a, T: ?core::marker::Sized> {
    inner: (Component<'a, T>,),
}

#[ergonomics::delegate(to = inner.0)]
impl<T: ?core::marker::Sized> Catalog<T> for Handle<'_, T> {
    type View<'a>
        = &'a T
    where
        Self: 'a,
        T: 'a;
    const KIND: core::primitive::u8 = 3;
    fn value(&self) -> Self::View<'_>;
    fn repeat<U, const N: core::primitive::usize>(&self) -> [U; N]
    where
        U: core::default::Default;
}

trait AsyncRead {
    async fn read(&self) -> core::primitive::u8;
}

#[ergonomics::delegate(to = inner.0)]
impl<T: ?core::marker::Sized> AsyncRead for Handle<'_, T> {
    #[delegate(method = ready)]
    async fn read(&self) -> core::primitive::u8;
}

pub fn exercise(input: &core::primitive::str) -> core::primitive::bool {
    let handle = Handle {
        inner: (Component { value: input },),
    };
    core::ptr::eq(handle.value(), input)
        && handle.repeat::<core::primitive::u8, 2>() == [0; 2]
        && handle.kind() == 3
}

pub async fn exercise_async() -> core::primitive::bool {
    Handle {
        inner: (Component { value: "ready" },),
    }
    .read()
    .await
        == 7
}
