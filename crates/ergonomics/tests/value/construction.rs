use super::{tracked, MoveOnly, Raw};
use ergonomics::Value;
use std::rc::Rc;

#[test]
fn raw_from_and_extraction_move_a_non_clone_inner_without_replacement() {
    let inner = tracked(&[1, 2, 3]);
    let address = inner.bytes.as_ptr();
    let drops = Rc::clone(&inner.drops);
    let value = Raw::from(inner);
    assert_eq!(value.as_ref().bytes.as_ptr(), address);
    assert_eq!(drops.get(), 0);
    let inner = value.into_inner();
    assert_eq!(inner.bytes.as_ptr(), address);
    assert_eq!(drops.get(), 0);
    drop(inner);
    assert_eq!(drops.get(), 1);
}

#[derive(Value)]
#[value(from, as_ref, into_inner)]
struct Named {
    inner: String,
}

#[test]
fn named_single_field_structs_use_the_same_selected_operations() {
    let inner = String::from("journal");
    let address = inner.as_ptr();
    let value = Named::from(inner);
    let borrowed: &String = value.as_ref();
    assert!(std::ptr::eq(borrowed, &value.inner));
    let extracted = value.into_inner();
    assert_eq!(extracted.as_ptr(), address);
}

struct Rejected {
    input: MoveOnly,
    code: u8,
}

#[derive(Value)]
#[value(try_from = Self::new, error = Rejected, as_ref, into_inner)]
struct Checked(MoveOnly);

impl Checked {
    fn new(mut value: MoveOnly) -> Result<Self, Rejected> {
        value.calls.set(value.calls.get() + 1);
        if value.bytes.is_empty() {
            return Err(Rejected {
                input: value,
                code: 17,
            });
        }
        value.bytes[0] = value.bytes[0].to_ascii_uppercase();
        Ok(Self(value))
    }
}

#[test]
fn checked_conversion_calls_the_constructor_once_and_keeps_its_normalized_result() {
    let inner = tracked(b"audit");
    let address = inner.bytes.as_ptr();
    let calls = Rc::clone(&inner.calls);
    let drops = Rc::clone(&inner.drops);
    let value = Checked::try_from(inner).ok().expect("valid checked value");
    assert_eq!(calls.get(), 1);
    assert_eq!(&*value.as_ref().bytes, b"Audit");
    assert_eq!(value.as_ref().bytes.as_ptr(), address);
    let extracted = value.into_inner();
    assert_eq!(calls.get(), 1);
    assert_eq!(drops.get(), 0);
    drop(extracted);
    assert_eq!(drops.get(), 1);
}

#[test]
fn checked_conversion_returns_the_original_error_without_requiring_error_traits() {
    let inner = tracked(&[]);
    let calls = Rc::clone(&inner.calls);
    let drops = Rc::clone(&inner.drops);
    let failure = Checked::try_from(inner).err().expect("invalid input");
    assert_eq!(failure.code, 17);
    assert!(Rc::ptr_eq(&failure.input.calls, &calls));
    assert!(Rc::ptr_eq(&failure.input.drops, &drops));
    assert_eq!(calls.get(), 1);
    assert_eq!(drops.get(), 0);
    drop(failure);
    assert_eq!(drops.get(), 1);
}
