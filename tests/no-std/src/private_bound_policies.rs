//! Private trait-bound policies compiled with warnings denied.

trait CloneCapability: Clone {}
impl<T: Clone> CloneCapability for T {}

#[derive(ergonomics::Clone)]
#[clone(bound(T: CloneCapability))]
struct Snapshot<T>(T);

trait CopyCapability: Copy {}
impl<T: Copy> CopyCapability for T {}

#[derive(Clone, ergonomics::Copy)]
#[copy(bound(T: CopyCapability))]
struct Handle<T>(T);

trait EqualityCapability: Eq {}
impl<T: Eq> EqualityCapability for T {}

#[derive(PartialEq, ergonomics::Eq)]
#[eq(bound(T: EqualityCapability))]
struct Key<T>(T);

fn clone_value<T: Clone>(value: &T) -> T {
    value.clone()
}

fn require_eq<T: Eq>() {}

pub fn exercise(value: u16) -> bool {
    let snapshot = clone_value(&Snapshot(value));
    let first = Handle(value);
    let second = first;
    require_eq::<Key<u16>>();
    snapshot.0 == first.0 && first.0 == second.0 && Key(first.0) == Key(second.0)
}
