//! Selected diagnostic fields use core paths with a renamed or absent prelude.

#![no_implicit_prelude]
#![deny(warnings)]
#![forbid(unsafe_code)]

extern crate core;
extern crate ergonomics;

pub struct Opaque;
pub struct Debug;
pub struct Result;

pub struct Source<'a, T: ?core::marker::Sized, const N: core::primitive::usize> {
    pub context: &'a T,
    pub name: &'a core::primitive::str,
    pub bytes: [core::primitive::u8; N],
}

pub struct View<'a> {
    pub name: &'a core::primitive::str,
    pub r#type: core::primitive::usize,
}

pub fn inspect<'a, T: ?core::marker::Sized, const N: core::primitive::usize>(
    source: &Source<'a, T, N>,
) -> View<'a> {
    View {
        name: source.name,
        r#type: N,
    }
}

#[derive(ergonomics::Debug)]
#[debug(explicit, non_exhaustive)]
pub struct Snapshot<'a, T: ?core::marker::Sized, const N: core::primitive::usize> {
    #[debug(summary = inspect::<T, N>, flatten(name, r#type))]
    pub source: Source<'a, T, N>,
    #[debug(redact, rename = "secret")]
    pub payload: &'a T,
}

#[derive(ergonomics::Debug)]
#[debug(non_exhaustive)]
pub enum Event {
    Idle,
    Count {
        #[debug(rename = "count")]
        value: core::primitive::u8,
    },
}

pub fn exercise(writer: &mut impl core::fmt::Write) -> core::fmt::Result {
    let context = [Opaque, Opaque];
    let value: Snapshot<'_, [Opaque], 3> = Snapshot {
        source: Source {
            context: &context,
            name: "packet",
            bytes: [1, 2, 3],
        },
        payload: &context,
    };
    let view = inspect(&value.source);
    core::assert_eq!(view.name, "packet");
    core::assert_eq!(view.r#type, 3);
    core::write!(
        writer,
        "{value:?}; {:?}; {:?}",
        Event::Idle,
        Event::Count { value: 4 }
    )
}
