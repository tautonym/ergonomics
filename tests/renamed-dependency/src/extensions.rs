//! Neither generated trait declarations nor implementations name the facade.

#![deny(warnings)]
#![forbid(unsafe_code)]

mod values {
    #[ease::extension(pub OptionExt)]
    impl<T> Option<T> {
        fn borrowed(&self) -> Option<&T> {
            self.as_ref()
        }

        fn replaced(&mut self, value: T) -> Option<T> {
            self.replace(value)
        }

        fn accepted(self, predicate: impl FnOnce(&T) -> bool) -> Result<T, Self>
        where
            Self: Sized,
        {
            match self {
                Some(value) if predicate(&value) => Ok(value),
                original => Err(original),
            }
        }
    }
}

pub fn exercise() -> bool {
    use values::OptionExt;

    let mut value = Some(7_u8);
    let original = value.replaced(9);
    let view: fn(&Option<u8>) -> Option<&u8> = <Option<u8> as OptionExt<u8>>::borrowed;
    original == Some(7) && view(&value) == Some(&9) && value.accepted(|value| *value > 0) == Ok(9)
}
