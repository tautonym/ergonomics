use super::hash_writes;
use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasherDefault, Hasher};
use std::marker::PhantomData;

struct Orders;

#[derive(
    ergonomics::Clone, ergonomics::Copy, ergonomics::PartialEq, ergonomics::Eq, ergonomics::Hash,
)]
struct Id<Tag> {
    value: u64,
    tag: PhantomData<Tag>,
}

impl<Tag> Id<Tag> {
    const fn new(value: u64) -> Self {
        Self {
            value,
            tag: PhantomData,
        }
    }
}

#[test]
fn tagged_ids_are_map_and_set_keys_without_traits_on_the_marker() {
    let first = Id::<Orders>::new(42);
    let equal = Id::<Orders>::new(42);
    let different = Id::<Orders>::new(43);
    assert!(first == equal);
    assert!(first != different);
    assert_eq!(hash_writes(&first), hash_writes(&equal));

    let mut records = HashMap::new();
    assert_eq!(records.insert(first, "pending"), None);
    assert_eq!(records.insert(equal, "complete"), Some("pending"));
    assert_eq!(records.get(&Id::<Orders>::new(42)), Some(&"complete"));
    assert_eq!(records.get(&different), None);
    assert_eq!(records.len(), 1);

    let mut seen = HashSet::new();
    assert!(seen.insert(first));
    assert!(!seen.insert(equal));
    assert!(seen.insert(different));
    assert_eq!(seen.len(), 2);
}

#[derive(Default)]
struct ConstantHasher;

impl Hasher for ConstantHasher {
    fn finish(&self) -> u64 {
        0
    }

    fn write(&mut self, _: &[u8]) {}
}

#[test]
fn ordinary_hash_collisions_still_use_the_derived_equality_policy() {
    let mut records = HashMap::<Id<Orders>, &str, BuildHasherDefault<ConstantHasher>>::default();
    records.insert(Id::new(1), "first");
    records.insert(Id::new(2), "second");

    assert_eq!(records.len(), 2);
    assert_eq!(records.get(&Id::new(1)), Some(&"first"));
    assert_eq!(records.get(&Id::new(2)), Some(&"second"));
    assert_eq!(records.get(&Id::new(3)), None);
}

trait Schema {
    type Key;
}

struct NumberSchema;

impl Schema for NumberSchema {
    type Key = u64;
}

#[derive(ergonomics::PartialEq, ergonomics::Eq, ergonomics::Hash)]
struct Projected<S: Schema> {
    value: S::Key,
}

#[test]
fn associated_field_types_determine_all_three_trait_requirements() {
    let first = Projected::<NumberSchema> { value: 7 };
    let equal = Projected::<NumberSchema> { value: 7 };
    let other = Projected::<NumberSchema> { value: 8 };

    assert!(first == equal);
    assert!(first != other);
    assert_eq!(hash_writes(&first), hash_writes(&equal));
    let mut set = HashSet::new();
    assert!(set.insert(first));
    assert!(!set.insert(equal));
    assert!(set.insert(other));
}

#[derive(ergonomics::PartialEq, ergonomics::Eq, ergonomics::Hash)]
struct Borrowed<'a, T: ?Sized, const N: usize> {
    value: &'a T,
    bytes: &'a [u8; N],
}

#[test]
fn borrowed_unsized_values_and_const_arrays_keep_value_comparison() {
    let first_text = String::from("audit.events");
    let second_text = String::from("audit.events");
    let first_bytes = [1, 2, 3];
    let second_bytes = [1, 2, 3];
    assert_ne!(first_text.as_ptr(), second_text.as_ptr());

    let first = Borrowed {
        value: first_text.as_str(),
        bytes: &first_bytes,
    };
    let equal = Borrowed {
        value: second_text.as_str(),
        bytes: &second_bytes,
    };
    assert!(first == equal);
    assert_eq!(hash_writes(&first), hash_writes(&equal));
    assert!(std::ptr::eq(first.value, first_text.as_str()));
    assert!(std::ptr::eq(equal.bytes, &second_bytes));
}

#[test]
fn ordinary_match_guards_use_the_selected_equality_for_constants() {
    const EXPECTED: Id<Orders> = Id::new(7);
    let value = Id::<Orders>::new(7);
    let matched = match value {
        candidate if candidate == EXPECTED => "matched",
        _ => "different",
    };
    assert_eq!(matched, "matched");
}
