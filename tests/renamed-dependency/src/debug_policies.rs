//! Callback paths and generated formatting work without an implicit prelude.

#![no_implicit_prelude]
#![deny(warnings)]
#![forbid(unsafe_code)]

extern crate core;
extern crate ease;

pub struct Opaque;

#[derive(ease::Debug)]
#[debug(explicit)]
pub struct Envelope<T> {
    #[debug(skip)]
    pub __ergonomics_debug: T,
    #[debug(summary = Self::count)]
    pub values: [T; 2],
    #[debug(show)]
    pub r#type: u8,
}

impl<T> Envelope<T> {
    fn count(values: &[T; 2]) -> usize {
        values.len()
    }
}

trait Inspect<T: ?core::marker::Sized> {
    fn inspect(value: &T) -> usize;
}

struct Inspector;

impl<T> Inspect<[T]> for Inspector {
    fn inspect(value: &[T]) -> usize {
        value.len()
    }
}

#[derive(ease::Debug)]
pub enum Event<T> {
    Named {
        #[debug(skip)]
        __ergonomics_field_0: T,
        #[debug(summary = <Inspector as Inspect<[T]>>::inspect)]
        r#match: [T; 2],
    },
    Hidden(#[debug(skip)] T),
    Ready,
}

fn label<'a>(value: &&'a str) -> &'a str {
    value
}

#[derive(ease::Debug)]
pub struct Borrowed<'a>(#[debug(summary = label)] pub &'a str);

pub fn exercise(writer: &mut impl core::fmt::Write) -> core::fmt::Result {
    let envelope = Envelope {
        __ergonomics_debug: Opaque,
        values: [Opaque, Opaque],
        r#type: 7,
    };
    let event = Event::Named {
        __ergonomics_field_0: Opaque,
        r#match: [Opaque, Opaque],
    };
    let borrowed = Borrowed("public label");
    let count = Envelope::<Opaque>::count(&envelope.values);
    let inspected = <Inspector as Inspect<[Opaque]>>::inspect(&envelope.values);
    let label = label(&borrowed.0);
    core::write!(
        writer,
        "{envelope:?}; {event:#?}; {borrowed:?}; {count}/{inspected}/{label}"
    )
}
