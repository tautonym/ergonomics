use super::{clone_value, require_eq};
use std::sync::atomic::{AtomicUsize, Ordering as AtomicOrdering};

mod qualified {
    pub(super) trait Snapshot: Clone {}
    impl<T: Clone> Snapshot for T {}
}

trait BorrowCapability<'a>: Clone {}
impl<'a, T: Clone> BorrowCapability<'a> for T {}

#[derive(ergonomics::Clone)]
#[clone(bound(T: qualified::Snapshot))]
struct Qualified<T>(T);

#[derive(ergonomics::Clone)]
#[clone(bound(for<'a> T: BorrowCapability<'a>))]
struct HigherRanked<T>(T);

#[test]
fn qualified_and_higher_ranked_predicates_keep_their_original_resolution() {
    let qualified = clone_value(&Qualified(String::from("module path")));
    let ranked = clone_value(&HigherRanked(String::from("all borrows")));
    assert_eq!(qualified.0, "module path");
    assert_eq!(ranked.0, "all borrows");
}

trait Schema {
    type Item;
}

struct NumberSchema;

impl Schema for NumberSchema {
    type Item = u16;
}

trait CopyItem: Copy {}
impl<T: Copy> CopyItem for T {}

#[derive(ergonomics::Clone, ergonomics::Copy)]
#[clone(bound(S::Item: Clone))]
#[copy(bound(S::Item: CopyItem))]
struct Projected<S: Schema>(S::Item);

#[test]
fn projected_predicates_do_not_require_the_schema_to_implement_field_traits() {
    let value = Projected::<NumberSchema>(29);
    let copied = value;
    let cloned = clone_value(&value);
    assert_eq!((value.0, copied.0, cloned.0), (29, 29, 29));
}

trait OwnerPolicy {}
impl<T> OwnerPolicy for SelfBound<T> {}

#[derive(ergonomics::Clone, ergonomics::Copy, PartialEq, ergonomics::Eq)]
#[clone(bound(Self: OwnerPolicy, T: Clone))]
#[copy(bound(Self: OwnerPolicy, T: Copy))]
#[eq(bound(Self: OwnerPolicy, T: Eq))]
struct SelfBound<T>(T);

#[test]
fn self_predicates_still_describe_the_actual_owner() {
    let first = SelfBound(31_u16);
    let second = first;
    let third = clone_value(&first);
    require_eq::<SelfBound<u16>>();
    assert!(first == second);
    assert_eq!(third.0, 31);
}

static CLONE_CALLS: AtomicUsize = AtomicUsize::new(0);

struct Instrumented<T>(T);

// This implementation is valid for non-Copy T as well. The concrete field
// used below is Copy, so the counter distinguishes cloning from copying.
impl<T: Clone> Clone for Instrumented<T> {
    fn clone(&self) -> Self {
        CLONE_CALLS.fetch_add(1, AtomicOrdering::Relaxed);
        Self(self.0.clone())
    }
}

impl<T: Copy> Copy for Instrumented<T> {}

trait CloneCapability: Clone {}
impl<T: Clone> CloneCapability for T {}

#[derive(ergonomics::Clone, ergonomics::Copy)]
#[clone(bound(T: CloneCapability))]
struct CopyWithClone<T>(T);

#[test]
fn explicit_clone_calls_the_field_clone_even_when_the_owner_is_copy() {
    CLONE_CALLS.store(0, AtomicOrdering::Relaxed);
    let first = CopyWithClone(Instrumented(8_u8));
    let copied = first;
    assert_eq!(CLONE_CALLS.load(AtomicOrdering::Relaxed), 0);
    let cloned = clone_value(&first);
    assert_eq!(CLONE_CALLS.load(AtomicOrdering::Relaxed), 1);
    assert_eq!((first.0 .0, copied.0 .0, cloned.0 .0), (8, 8, 8));
}
