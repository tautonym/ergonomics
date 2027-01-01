use super::{tracked, MoveOnly};
use ergonomics::Value;
use std::cell::Cell;
use std::rc::Rc;

#[derive(Value)]
#[value(as_ref, into_inner)]
struct CopyOwner<'a>((u8, &'a Cell<usize>));

impl Drop for CopyOwner<'_> {
    fn drop(&mut self) {
        self.0 .1.set(self.0 .1.get() + 1);
    }
}

#[test]
fn legal_copy_extraction_from_a_drop_owner_keeps_its_destructor() {
    let drops = Cell::new(0);
    let value = CopyOwner((8, &drops));
    assert_eq!(value.as_ref().0, 8);
    assert_eq!(drops.get(), 0);
    let inner = value.into_inner();
    assert_eq!(inner.0, 8);
    assert!(std::ptr::eq(inner.1, &drops));
    assert_eq!(drops.get(), 1);
}

#[derive(Value)]
#[value(from, as_ref)]
struct BorrowedDropOwner(MoveOnly);

impl Drop for BorrowedDropOwner {
    fn drop(&mut self) {
        self.0.calls.set(self.0.calls.get() + 1);
    }
}

#[test]
fn selected_borrowing_works_for_non_copy_drop_owners() {
    let inner = tracked(b"drop");
    let calls = Rc::clone(&inner.calls);
    let drops = Rc::clone(&inner.drops);
    let value = BorrowedDropOwner::from(inner);
    assert!(std::ptr::eq(value.as_ref(), &value.0));
    assert_eq!(calls.get(), 0);
    drop(value);
    assert_eq!(calls.get(), 1);
    assert_eq!(drops.get(), 1);
}

#[derive(Value)]
#[value(try_from = Self::new, error = (), as_ref)]
pub struct OpenValue(pub u8);

impl OpenValue {
    fn new(value: u8) -> Result<Self, ()> {
        (value != 0).then_some(Self(value)).ok_or(())
    }
}

#[test]
fn checked_adapters_do_not_rewrite_the_authors_representation_visibility() {
    assert!(OpenValue::try_from(0).is_err());
    let manually_constructed = OpenValue(0);
    assert_eq!(*manually_constructed.as_ref(), 0);
}

#[allow(non_upper_case_globals)]
mod hygiene {
    pub const value: u8 = 90;
    pub const inner: u8 = 91;

    #[derive(ergonomics::Value)]
    #[value(from, as_ref, into_inner)]
    pub struct Named<const N: usize> {
        r#type: [u8; N],
    }
}

#[test]
fn raw_field_names_and_surrounding_constants_do_not_capture_generated_bindings() {
    let value = hygiene::Named::from([2u8, 3]);
    assert_eq!(value.as_ref(), &[2, 3]);
    assert_eq!(value.into_inner(), [2, 3]);
    assert_eq!((hygiene::value, hygiene::inner), (90, 91));
}
