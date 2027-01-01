use core::hash::{Hash, Hasher};
use core::marker::PhantomData;
use std::collections::hash_map::DefaultHasher;

pub struct NoTraits;

#[derive(
    ergonomics::Clone,
    ergonomics::Copy,
    ergonomics::Default,
    ergonomics::PartialEq,
    ergonomics::Eq,
    ergonomics::Hash,
    ergonomics::PartialOrd,
    ergonomics::Ord,
    ergonomics::Debug,
)]
#[debug(explicit)]
pub struct Handle<T> {
    #[cfg(test)]
    #[default(7)]
    #[debug(show)]
    pub value: u8,
    #[cfg(any())]
    #[debug(show)]
    pub removed: T,
    #[debug(skip)]
    pub marker: PhantomData<fn() -> T>,
}

fn clone_value<T: Clone>(value: &T) -> T {
    value.clone()
}

fn copied<T: Copy>(value: T) -> (T, T) {
    (value, value)
}

#[test]
fn disabled_payloads_add_no_clone_copy_default_or_debug_bound() {
    let value = Handle::<NoTraits>::default();
    let clone = clone_value(&value);
    let (first, second) = copied(value);
    assert_eq!((clone.value, first.value, second.value), (7, 7, 7));
    assert_eq!(format!("{clone:?}"), "Handle { value: 7, .. }");
}

#[test]
fn selected_fields_define_equality_and_order_without_payload_bounds() {
    let first = Handle::<NoTraits>::default();
    let second = Handle {
        value: 8,
        marker: PhantomData,
    };
    assert!(first < second);
    assert_eq!(first.cmp(&second), core::cmp::Ordering::Less);
    assert_eq!(first, clone_value(&first));
}

#[test]
fn hashing_ignores_removed_fields_and_retains_selected_field_order() {
    let value = Handle::<NoTraits>::default();
    let mut actual = DefaultHasher::new();
    let mut expected = DefaultHasher::new();
    value.hash(&mut actual);
    value.value.hash(&mut expected);
    value.marker.hash(&mut expected);
    assert_eq!(actual.finish(), expected.finish());
}
