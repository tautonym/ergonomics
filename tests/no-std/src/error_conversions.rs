//! Conversion-only errors with core paths and no implicit prelude.
#![no_implicit_prelude]
#![deny(warnings)]
#![forbid(unsafe_code)]

extern crate core;
extern crate ergonomics;

pub struct Error;
pub struct From;
pub struct Option;
pub struct None;
pub struct Display;
pub struct Opaque;

#[derive(ergonomics::Debug, ergonomics::Error)]
#[debug(explicit)]
#[error("converted value")]
pub struct Leaf<T: ?core::marker::Sized>(
    #[from(no_source)]
    #[debug(redact)]
    pub T,
);

#[derive(ergonomics::Debug, ergonomics::Error)]
#[error("borrowed {0}")]
pub struct Borrowed<'input>(#[from(no_source)] pub &'input core::primitive::str);

#[derive(ergonomics::Debug, ergonomics::Error)]
#[error("conditional {0}")]
pub struct Conditional<T>(#[from(no_source)] pub T);

#[derive(ergonomics::Debug, ergonomics::Error)]
#[error("cause {0}")]
pub struct Cause(pub core::primitive::u8);

#[derive(ergonomics::Debug, ergonomics::Error)]
#[error("operation {0}")]
pub struct Operation(#[from] pub Cause);

pub fn convert<T>(value: T) -> Leaf<T> {
    <Leaf<T> as core::convert::From<T>>::from(value)
}

pub fn exercise(input: &core::primitive::str) -> core::primitive::bool {
    let borrowed = <Borrowed<'_> as core::convert::From<&core::primitive::str>>::from(input);
    let leaf = convert(Opaque);
    let conditional = <Conditional<Opaque> as core::convert::From<Opaque>>::from(Opaque);
    let operation = <Operation as core::convert::From<Cause>>::from(Cause(7));
    let selected = match core::error::Error::source(&operation) {
        core::option::Option::Some(cause) => cause.is::<Cause>(),
        core::option::Option::None => false,
    };
    let _ = conditional.0;
    core::error::Error::source(&borrowed).is_none()
        && core::error::Error::source(&leaf).is_none()
        && borrowed.0 == input
        && operation.0 .0 == 7
        && selected
}
