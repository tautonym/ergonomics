//! Borrowed record checks work without the implicit prelude or a runtime.

#![no_implicit_prelude]
#![deny(warnings)]
#![forbid(unsafe_code)]

extern crate core;
extern crate ergonomics;

pub struct Opaque(pub u8);
pub struct Result;
pub struct Ok;
pub struct Err;

#[derive(ergonomics::Validate)]
#[validate(error = &'_ str, check(Self::relation))]
pub struct Record<'a, T: ?core::marker::Sized> {
    pub payload: &'a T,
    #[validate(nonempty)]
    pub name: &'a str,
    #[validate(positive)]
    pub count: u16,
}

fn nonempty(value: &str) -> core::result::Result<(), &str> {
    if value.is_empty() {
        core::result::Result::Err(value)
    } else {
        core::result::Result::Ok(())
    }
}

fn positive(value: &u16) -> core::result::Result<(), &'static str> {
    if *value == 0 {
        core::result::Result::Err("zero")
    } else {
        core::result::Result::Ok(())
    }
}

impl<T: ?core::marker::Sized> Record<'_, T> {
    fn relation(&self) -> core::result::Result<(), &str> {
        if <usize as core::convert::From<u16>>::from(self.count) > self.name.len() {
            core::result::Result::Err(self.name)
        } else {
            core::result::Result::Ok(())
        }
    }
}

pub fn borrowed<'owner, T: ?core::marker::Sized>(
    value: &'owner Record<'_, T>,
) -> core::result::Result<(), &'owner str> {
    value.validate()
}

pub struct Failure;

fn accept<T: ?core::marker::Sized>(_: &T) -> core::result::Result<(), Failure> {
    core::result::Result::Ok(())
}

#[derive(ergonomics::Validate)]
#[validate(error = Failure)]
pub struct Tail<T: ?core::marker::Sized>(#[validate(accept::<T>)] pub T);

#[derive(ergonomics::Validate)]
#[validate(error = (), check(unit), name = r#gen, vis = pub(crate))]
pub struct Unit;

fn unit(_: &Unit) -> core::result::Result<(), ()> {
    core::result::Result::Ok(())
}

pub fn exercise() {
    let opaque = Opaque(7);
    let value = Record {
        payload: &opaque,
        name: "events",
        count: 3,
    };
    core::assert_eq!(borrowed(&value), core::result::Result::Ok(()));
    core::assert_eq!(value.payload.0, 7);
    let invalid = Record {
        payload: &opaque,
        name: "x",
        count: 2,
    };
    core::assert_eq!(invalid.validate(), core::result::Result::Err("x"));
    let tail = Tail([1_u8, 2, 3]);
    let view: &Tail<[u8]> = &tail;
    core::assert!(view.validate().is_ok());
    core::assert_eq!(Unit.r#gen(), core::result::Result::Ok(()));
}
