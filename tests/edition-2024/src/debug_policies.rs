//! Selected variants borrow summary inputs using Rust 2024 match semantics.

#![deny(warnings)]
#![forbid(unsafe_code)]

pub struct Opaque;

fn count<T, const N: usize>(_: &[T; N]) -> usize {
    N
}

#[derive(ergonomics::Debug)]
#[debug(explicit)]
pub enum Event<'a, T: ?Sized, const N: usize> {
    Named {
        #[debug(skip)]
        context: &'a T,
        #[debug(summary = count::<u8, N>)]
        bytes: [u8; N],
        #[debug(show)]
        r#type: u8,
    },
    Tuple(
        #[debug(skip)] &'a T,
        #[debug(summary = Self::label)] &'a str,
    ),
    Hidden(#[debug(skip)] &'a T),
    Ready,
}

impl<T: ?Sized, const N: usize> Event<'_, T, N> {
    fn label<'a>(value: &&'a str) -> &'a str {
        value
    }
}

pub fn exercise(writer: &mut impl core::fmt::Write) -> core::fmt::Result {
    let opaque = [Opaque, Opaque];
    let bytes = [1, 2];
    let label = "public label";
    let named: Event<'_, [Opaque], 2> = Event::Named {
        context: &opaque,
        bytes,
        r#type: 4,
    };
    let tuple: Event<'_, [Opaque], 2> = Event::Tuple(&opaque, label);
    let hidden: Event<'_, [Opaque], 2> = Event::Hidden(&opaque);
    let count = count(&bytes);
    let label = Event::<[Opaque], 2>::label(&label);
    write!(writer, "{named:?}; {tuple:#?}; {hidden:?}; {count}/{label}")
}
