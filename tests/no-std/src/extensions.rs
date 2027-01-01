//! Extension declarations and implementations need only core Rust.

#![deny(warnings)]
#![forbid(unsafe_code)]

#[ergonomics::extension(pub SliceExt)]
impl<T> [T] {
    fn selected(&self, index: usize) -> Option<&T> {
        self.get(index)
    }

    fn replace_at(&mut self, index: usize, value: T) -> T {
        core::mem::replace(&mut self[index], value)
    }
}

#[ergonomics::extension(pub ArrayExt)]
impl<T, const N: usize> [T; N] {
    fn into_first(self) -> Option<T> {
        self.into_iter().next()
    }

    fn inspected<R>(&self, inspect: impl FnOnce(&[T; N]) -> R) -> R {
        inspect(self)
    }
}

#[ergonomics::extension(pub BorrowedExt)]
impl<'stored, T: ?Sized> &'stored T {
    fn stored(&self) -> &'stored T {
        self
    }
}

pub fn exercise() -> bool {
    let mut bytes = [1_u8, 2, 3];
    let previous = bytes.as_mut_slice().replace_at(1, 9);
    let view: fn(&[u8], usize) -> Option<&u8> = <[u8] as SliceExt<u8>>::selected;
    let total = bytes.inspected(|values| values.iter().map(|byte| u16::from(*byte)).sum::<u16>());
    let text = "core";
    previous == 2
        && view(&bytes, 1) == Some(&9)
        && total == 13
        && bytes.into_first() == Some(1)
        && text.stored() == "core"
}
