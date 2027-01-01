//! The new Access options do not depend on the facade's dependency name.

#[derive(ease::Access, ease::Clone, ease::Copy)]
pub struct Cursor<'a, T: ?Sized> {
    #[get(copy, const_fn, receiver = self, name = current)]
    value: &'a T,
    #[get(copy, const_fn)]
    offset: usize,
}

pub const fn select<'a, T: ?Sized>(cursor: Cursor<'a, T>) -> (&'a T, usize) {
    (cursor.current(), cursor.offset())
}

const CURSOR: Cursor<'static, str> = Cursor {
    value: "renamed",
    offset: 4,
};

pub const SELECTED: (&str, usize) = select(CURSOR);
const _: () = assert!(SELECTED.1 == 4);
