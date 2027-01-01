use super::{clone_value, hash_of, require_eq};
use core::cmp::Ordering;
use core::hash::Hash;
use std::collections::HashMap;

// Each private capability below is used only by its own derive predicate.
// A use in another signature or another derive could conceal the warning.
trait CanClone: Clone {}
impl<T: Clone> CanClone for T {}

#[derive(ergonomics::Clone)]
#[clone(bound(T: CanClone))]
struct CloneOnly<T>(T);

#[test]
fn a_clone_override_is_a_real_use_of_its_private_capability() {
    let value = CloneOnly(String::from("shared policy"));
    let copied = clone_value(&value);
    assert_eq!(copied.0, value.0);
    assert_ne!(copied.0.as_ptr(), value.0.as_ptr());
}

trait CanCopy: Copy {}
impl<T: Copy> CanCopy for T {}

#[derive(Clone, ergonomics::Copy)]
#[copy(bound(T: CanCopy))]
struct CopyOnly<T>(T);

#[test]
fn a_copy_override_is_used_with_an_independently_derived_clone() {
    let first = CopyOnly(17_u16);
    let second = first;
    assert_eq!((first.0, second.0), (17, 17));
}

trait CanCompare: PartialEq {}
impl<T: PartialEq> CanCompare for T {}

#[derive(ergonomics::PartialEq)]
#[partial_eq(bound(T: CanCompare))]
struct EqualityOnly<T>(T);

#[test]
fn a_partial_eq_override_is_a_real_use_of_its_private_capability() {
    assert!(EqualityOnly(String::from("same")) == EqualityOnly(String::from("same")));
    assert!(EqualityOnly(1_u8) != EqualityOnly(2));
}

trait CanEqual: Eq {}
impl<T: Eq> CanEqual for T {}

#[derive(PartialEq, ergonomics::Eq)]
#[eq(bound(T: CanEqual))]
struct EqualityMarker<T>(T);

#[test]
fn an_eq_override_is_used_with_an_independently_derived_partial_eq() {
    require_eq::<EqualityMarker<u8>>();
    assert!(EqualityMarker(3_u8) == EqualityMarker(3));
    assert!(EqualityMarker(3_u8) != EqualityMarker(4));
}

trait CanHash: Hash {}
impl<T: Hash> CanHash for T {}

#[derive(ergonomics::Hash)]
#[hash(bound(T: CanHash))]
struct HashOnly<T>(T);

#[test]
fn a_hash_override_is_a_real_use_of_its_private_capability() {
    assert_eq!(hash_of(&HashOnly(41_u64)), hash_of(&41_u64));
}

trait CanPartiallyOrder: PartialOrd {}
impl<T: PartialOrd> CanPartiallyOrder for T {}

#[derive(PartialEq, ergonomics::PartialOrd)]
#[partial_ord(bound(T: CanPartiallyOrder))]
struct PartialOrderOnly<T>(T);

#[test]
fn a_partial_ord_override_preserves_partial_comparison() {
    assert_eq!(
        PartialOrderOnly(1.5_f64).partial_cmp(&PartialOrderOnly(2.0)),
        Some(Ordering::Less)
    );
    assert_eq!(
        PartialOrderOnly(f64::NAN).partial_cmp(&PartialOrderOnly(2.0)),
        None
    );
}

trait CanOrder: Ord {}
impl<T: Ord> CanOrder for T {}

#[derive(PartialEq, Eq, PartialOrd, ergonomics::Ord)]
#[ord(bound(T: CanOrder))]
struct OrderOnly<T>(T);

#[test]
fn an_ord_override_composes_with_builtin_comparison_traits() {
    let left = OrderOnly(2_u8);
    let right = OrderOnly(5);
    assert_eq!(left.cmp(&right), Ordering::Less);
    assert_eq!(left.partial_cmp(&right), Some(left.cmp(&right)));
}

trait ClonePolicy: Clone {}
impl<T: Clone> ClonePolicy for T {}

#[derive(ergonomics::Clone, ergonomics::Copy)]
#[clone(bound(T: ClonePolicy))]
struct OwnCopy<T>(T);

trait EqualityPolicy: PartialEq {}
impl<T: PartialEq> EqualityPolicy for T {}

#[derive(ergonomics::PartialEq, ergonomics::Eq, ergonomics::Hash)]
#[partial_eq(bound(T: EqualityPolicy))]
struct OwnKey<T>(T);

trait OrderingPolicy: Ord {}
impl<T: Ord> OrderingPolicy for T {}

#[derive(ergonomics::PartialEq, ergonomics::Eq, ergonomics::PartialOrd, ergonomics::Ord)]
#[ord(bound(T: OrderingPolicy))]
struct OwnOrder<T>(T);

#[test]
fn one_explicit_policy_composes_with_other_inferred_own_derives() {
    let copy = OwnCopy(11_u32);
    let another = copy;
    assert_eq!(clone_value(&copy).0, another.0);

    let entries = HashMap::from([(OwnKey(7_u32), "retained")]);
    assert_eq!(entries.get(&OwnKey(7)), Some(&"retained"));
    assert_eq!(entries.get(&OwnKey(8)), None);

    let left = OwnOrder(4_u32);
    let right = OwnOrder(9);
    assert_eq!(left.cmp(&right), Ordering::Less);
    assert_eq!(left.partial_cmp(&right), Some(left.cmp(&right)));
}
