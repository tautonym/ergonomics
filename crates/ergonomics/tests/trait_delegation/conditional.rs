struct Inner(u8);
impl Inner {
    fn read(&self) -> u8 {
        self.0
    }
    fn partner<'a>(&self, other: &'a Handle) -> &'a Handle {
        other
    }
}

trait Qualified {
    type Output;
    const TAG: u8;
    fn read(&self) -> Self::Output;
    fn local(&self) -> u8;
    fn partner<'a>(&self, other: &'a Self) -> &'a Self;
}

struct Handle(Inner);

#[ergonomics::delegate(to = 0)]
impl Qualified for Handle {
    #[cfg(not(test))]
    type Output = MissingType;
    #[cfg(test)]
    type Output = u8;
    #[cfg(not(test))]
    const TAG: u8 = missing_constant();
    #[cfg(test)]
    const TAG: u8 = 5;

    #[doc = "Authored docs remain on the selected trait implementation."]
    #[inline]
    fn read(&self) -> Self::Output;

    #[cfg(not(test))]
    fn local(&self) -> u8 {
        missing_method()
    }
    #[cfg(test)]
    fn local(&self) -> u8 {
        Self::TAG
    }

    fn partner<'a>(&self, other: &'a Self) -> &'a Self;
}

#[test]
fn retained_associated_items_and_bodies_keep_their_authored_cfg() {
    let handle = Handle(Inner(18));
    assert_eq!(handle.read(), 18);
    assert_eq!(handle.local(), 5);
    assert_eq!(<Handle as Qualified>::TAG, 5);
}

#[test]
fn self_in_arguments_and_outputs_remains_the_wrapper() {
    let first = Handle(Inner(1));
    let second = Handle(Inner(2));
    assert!(std::ptr::eq(first.partner(&second), &second));
}
