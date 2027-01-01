//! Private trait-bound policies compiled with warnings denied.

trait SnapshotCapability<'a>: Clone {}
impl<'a, T: Clone> SnapshotCapability<'a> for T {}

#[derive(ease::Clone)]
#[clone(bound(for<'a> T: SnapshotCapability<'a>))]
struct Snapshot<T>(T);

trait Schema {
    type Key;
}

struct Counters;

impl Schema for Counters {
    type Key = u16;
}

trait CopyCapability: Copy {}
impl<T: Copy> CopyCapability for T {}

#[derive(ease::Clone, ease::Copy)]
#[clone(bound(S::Key: Clone))]
#[copy(bound(S::Key: CopyCapability))]
struct Handle<S: Schema>(S::Key);

trait EqualityCapability: Eq {}
impl<T: Eq> EqualityCapability for T {}

#[derive(PartialEq, ease::Eq)]
#[eq(bound(T: EqualityCapability))]
struct Key<T>(T);

fn clone_value<T: Clone>(value: &T) -> T {
    value.clone()
}

fn require_eq<T: Eq>() {}

pub fn exercise(value: u16) -> bool {
    let snapshot = clone_value(&Snapshot(value));
    let first = Handle::<Counters>(value);
    let second = first;
    require_eq::<Key<u16>>();
    snapshot.0 == first.0 && first.0 == second.0 && Key(first.0) == Key(second.0)
}
