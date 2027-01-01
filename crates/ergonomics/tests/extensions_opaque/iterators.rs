use std::ops::Deref;

#[ergonomics::extension(SliceExt)]
impl<T> [T] {
    fn values<'call>(&'call self) -> impl DoubleEndedIterator<Item = &'call T> + ExactSizeIterator
    where
        T: 'call,
    {
        self.iter()
    }
}

struct NoTraits(u8);

#[test]
fn generic_foreign_slices_return_original_borrows_with_authored_bounds() {
    let source = [NoTraits(3), NoTraits(7)];
    let mut values = source.as_slice().values();
    assert_eq!(values.len(), 2);
    let last = values.next_back().unwrap();
    assert_eq!(last.0, 7);
    assert!(std::ptr::eq(last, &source[1]));
    assert!(std::ptr::eq(values.next().unwrap(), &source[0]));
}

#[ergonomics::extension(ArrayExt)]
impl<const N: usize> [u8; N] {
    fn produced<const M: usize>(
        seed: Self,
    ) -> impl DoubleEndedIterator<Item = u8> + ExactSizeIterator
    where
        Self: Sized,
    {
        [seed[0]; M].into_iter()
    }
}

#[test]
fn associated_opaque_functions_keep_owner_and_operation_const_parameters() {
    let mut output = ArrayExt::<2>::produced::<3>([9, 8]);
    assert_eq!(output.len(), 3);
    assert_eq!(output.next_back(), Some(9));
    assert_eq!(output.collect::<Vec<_>>(), [9, 9]);
}

#[ergonomics::extension(TextExt)]
impl str {
    fn borrowed(&self) -> impl Deref<Target = Self> + '_ {
        self
    }
}

#[test]
fn self_in_an_opaque_associated_bound_supports_an_unsized_owner() {
    let text = String::from("borrowed");
    let view = text.as_str().borrowed();
    assert!(std::ptr::eq(&*view, text.as_str()));
}

#[ergonomics::extension(ValueExt)]
impl u8 {
    fn current(&self) -> u8 {
        *self
    }

    fn values(&self) -> impl DoubleEndedIterator<Item = u8> + ExactSizeIterator
    where
        Self: Sized,
    {
        0..*self
    }
}

impl ValueExt for u16 {
    fn current(&self) -> u8 {
        *self as u8
    }

    fn values(&self) -> impl DoubleEndedIterator<Item = u8> + ExactSizeIterator {
        vec![*self as u8].into_iter()
    }
}

fn selected(value: &u8, qualified: bool) -> impl DoubleEndedIterator<Item = u8> + '_ {
    if qualified {
        ValueExt::values(value)
    } else {
        value.values()
    }
}

#[test]
fn ordinary_implementations_dispatch_and_qualification_keep_trait_identity() {
    let value = 4_u8;
    assert_eq!(
        selected(&value, true).collect::<Vec<_>>(),
        selected(&value, false).collect::<Vec<_>>()
    );
    assert_eq!(7_u16.values().collect::<Vec<_>>(), [7]);
    let object: &dyn ValueExt = &value;
    assert_eq!(object.current(), 4);
}
