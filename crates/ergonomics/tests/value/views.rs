use super::{tracked, MoveOnly, Raw};
use ergonomics::Value;
use std::cell::Cell;
use std::ops::Deref;
use std::rc::Rc;

#[test]
fn exact_as_ref_borrows_the_field_itself_and_supports_unsized_tails() {
    let value = Raw::from([1u8, 2, 3]);
    let exact: &[u8; 3] = value.as_ref();
    assert!(std::ptr::eq(exact, &value.0));
    let erased: &Raw<[u8]> = &value;
    let slice: &[u8] = erased.as_ref();
    assert_eq!(slice, &[1, 2, 3]);
    assert_eq!(slice.as_ptr(), value.0.as_ptr());
}

#[derive(Value)]
#[value(as_ref(deref), into_inner)]
struct View<P: ?Sized>(P);

#[test]
fn deref_views_use_the_selected_inner_target_for_strings_and_vectors() {
    let label = View(String::from("worker"));
    let text: &str = label.as_ref();
    assert_eq!(text, "worker");
    assert_eq!(text.as_ptr(), label.0.as_ptr());
    let bytes = View(vec![1u8, 2, 3]);
    let slice: &[u8] = bytes.as_ref();
    assert_eq!(slice, &[1, 2, 3]);
    assert_eq!(slice.as_ptr(), bytes.0.as_ptr());
}

struct CountedPointer<T: ?Sized> {
    value: Box<T>,
    dereferences: Rc<Cell<usize>>,
}

impl<T: ?Sized> Deref for CountedPointer<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        self.dereferences.set(self.dereferences.get() + 1);
        &self.value
    }
}

#[test]
fn a_deref_view_calls_deref_once_without_requiring_the_payload_to_clone() {
    let calls = Rc::new(Cell::new(0));
    let payload = tracked(b"move only");
    let value = View(CountedPointer {
        value: Box::new(payload),
        dereferences: Rc::clone(&calls),
    });
    let inner: &MoveOnly = value.as_ref();
    assert!(std::ptr::eq(inner, value.0.value.as_ref()));
    assert_eq!(calls.get(), 1);
    let pointer = value.into_inner();
    assert_eq!(calls.get(), 1);
    assert_eq!(&*pointer.value.bytes, b"move only");
}

#[test]
fn the_deref_operation_does_not_constrain_independent_extraction() {
    let value = View(19u16);
    assert_eq!(value.into_inner(), 19);
}
