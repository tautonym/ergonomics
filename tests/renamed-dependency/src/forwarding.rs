//! The attribute and generated core paths tolerate a renamed facade.

#![deny(warnings)]
#![forbid(unsafe_code)]

#[derive(ease::Clone, ease::Copy)]
struct State<'a, T: ?Sized> {
    value: &'a T,
    sequence: u64,
}

#[derive(ease::Clone, ease::Copy)]
pub struct Cursor<'a, T: ?Sized> {
    nested: (State<'a, T>,),
}

#[ease::forward(fields = nested.0, copy)]
impl<'a, T: ?Sized> Cursor<'a, T> {
    #[forward(field = value)]
    pub const fn current(self) -> &'a T;

    pub const fn sequence(&self) -> u64;
}

#[ease::forward(fields = nested.0, borrow)]
impl<'a, T: ?Sized> Cursor<'a, T> {
    #[forward(field = sequence)]
    pub const fn sequence_ref(&self) -> &u64;
}

const CURSOR: Cursor<'static, str> = Cursor {
    nested: (State {
        value: "renamed",
        sequence: 11,
    },),
};

pub const OBSERVED: (&str, u64) = (CURSOR.current(), *CURSOR.sequence_ref());
const _: () = assert!(CURSOR.sequence() == 11 && OBSERVED.1 == 11);
