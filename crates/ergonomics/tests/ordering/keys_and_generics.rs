use super::require_ordered;
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::marker::PhantomData;

struct Orders;

#[derive(
    ergonomics::Clone,
    ergonomics::Copy,
    ergonomics::PartialEq,
    ergonomics::Eq,
    ergonomics::PartialOrd,
    ergonomics::Ord,
)]
struct Id<Tag> {
    value: u64,
    tag: PhantomData<Tag>,
}

impl<Tag> Id<Tag> {
    fn new(value: u64) -> Self {
        Self {
            value,
            tag: PhantomData,
        }
    }
}

#[test]
fn typed_keys_support_sorted_collections_without_traits_on_the_marker() {
    let mut records = BTreeMap::new();
    records.insert(Id::<Orders>::new(30), "last");
    records.insert(Id::<Orders>::new(10), "first");
    records.insert(Id::<Orders>::new(20), "middle");
    assert_eq!(records.insert(Id::new(20), "updated"), Some("middle"));
    let selected: Vec<_> = records
        .range(Id::new(15)..=Id::new(30))
        .map(|(id, value)| (id.value, *value))
        .collect();
    assert_eq!(selected, [(20, "updated"), (30, "last")]);

    let mut ids = [Id::<Orders>::new(3), Id::new(1), Id::new(2)];
    ids.sort();
    assert_eq!(ids.map(|id| id.value), [1, 2, 3]);
    let distinct: BTreeSet<_> = [Id::<Orders>::new(1), Id::new(1), Id::new(2)]
        .into_iter()
        .collect();
    assert_eq!(distinct.len(), 2);
}

trait Schema {
    type Key;
}

struct NumberSchema;

impl Schema for NumberSchema {
    type Key = u64;
}

#[derive(ergonomics::PartialEq, ergonomics::Eq, ergonomics::PartialOrd, ergonomics::Ord)]
struct Projected<S: Schema>(S::Key);

// Check trait availability only; no function address ordering is asserted.
// The compiler's function-pointer comparison warning remains user-visible
// outside this deliberately scoped compile-only acceptance case.
#[allow(unpredictable_function_pointer_comparisons)]
mod function_pointer_bounds {
    #[derive(ergonomics::PartialEq, ergonomics::Eq, ergonomics::PartialOrd, ergonomics::Ord)]
    pub struct Factory<T>(pub fn() -> T);
}

struct Container<T> {
    value: u16,
    marker: PhantomData<T>,
}

impl<T> PartialEq for Container<T> {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

impl<T> Eq for Container<T> {}

impl<T> PartialOrd for Container<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<T> Ord for Container<T> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.value.cmp(&other.value)
    }
}

#[derive(ergonomics::PartialEq, ergonomics::Eq, ergonomics::PartialOrd, ergonomics::Ord)]
struct Wrapped<T>(Container<T>);

#[test]
fn complete_field_types_determine_projection_function_and_container_requirements() {
    require_ordered::<function_pointer_bounds::Factory<Orders>>();
    require_ordered::<Projected<NumberSchema>>();
    require_ordered::<Wrapped<Orders>>();
    assert!(Projected::<NumberSchema>(3) < Projected::<NumberSchema>(8));
    let left = Wrapped::<Orders>(Container {
        value: 1,
        marker: PhantomData,
    });
    let right = Wrapped::<Orders>(Container {
        value: 2,
        marker: PhantomData,
    });
    assert_eq!(left.cmp(&right), Ordering::Less);
}

#[derive(ergonomics::PartialEq, ergonomics::Eq, ergonomics::PartialOrd, ergonomics::Ord)]
struct Borrowed<'a, T: ?Sized, const N: usize>
where
    T: 'a,
{
    value: &'a T,
    bytes: &'a [u8; N],
}

#[test]
fn named_borrows_unsized_referents_and_const_arrays_keep_value_ordering() {
    let left_text = String::from("events");
    let right_text = String::from("events");
    let left = Borrowed {
        value: left_text.as_str(),
        bytes: &[1, 2, 3],
    };
    let right = Borrowed {
        value: right_text.as_str(),
        bytes: &[1, 2, 4],
    };
    assert!(!std::ptr::eq(left.value, right.value));
    assert_eq!(left.partial_cmp(&right), Some(Ordering::Less));
    assert_eq!(left.cmp(&right), Ordering::Less);
    assert!(std::ptr::eq(left.value, left_text.as_str()));
}

#[derive(ergonomics::PartialEq, ergonomics::Eq, ergonomics::PartialOrd, ergonomics::Ord)]
struct Tail<T: ?Sized>(u8, T);

#[test]
fn genuinely_unsized_owners_do_not_acquire_a_sized_requirement() {
    require_ordered::<Tail<str>>();
    require_ordered::<Tail<[u8]>>();
    let left = Tail(1, [3_u8, 5]);
    let right = Tail(1, [3_u8, 8, 13]);
    let left: &Tail<[u8]> = &left;
    let right: &Tail<[u8]> = &right;
    assert_eq!(left.partial_cmp(right), Some(Ordering::Less));
    assert_eq!(left.cmp(right), Ordering::Less);
}

#[test]
fn standard_min_max_and_clamp_use_the_total_order() {
    let low = Id::<Orders>::new(1);
    let middle = Id::<Orders>::new(5);
    let high = Id::<Orders>::new(9);
    assert_eq!(low.min(high).value, 1);
    assert_eq!(low.max(high).value, 9);
    assert_eq!(low.clamp(middle, high).value, 5);
    assert_eq!(middle.clamp(low, high).value, 5);
    assert_eq!(high.clamp(low, middle).value, 5);
}
