//! Private trait-bound policies compiled with warnings denied.

trait CloneCapability: Clone {}
impl<T: Clone> CloneCapability for T {}

#[derive(ergonomics::Clone)]
#[clone(bound(T: CloneCapability))]
enum Snapshot<T> {
    Current { r#type: T },
}

trait CopyCapability: Copy {}
impl<T: Copy> CopyCapability for T {}

#[derive(Clone, ergonomics::Copy)]
#[copy(bound(T: CopyCapability))]
enum Handle<T> {
    Current(T),
}

trait EqualityCapability: Eq {}
impl<T: Eq> EqualityCapability for T {}

#[derive(PartialEq, ergonomics::Eq)]
#[eq(bound(T: EqualityCapability))]
enum Key<T> {
    Current { value: T },
}

fn clone_value<T: Clone>(value: &T) -> T {
    value.clone()
}

fn require_eq<T: Eq>() {}

pub fn exercise(value: u16) -> bool {
    let snapshot = clone_value(&Snapshot::Current { r#type: value });
    let first = Handle::Current(value);
    let second = first;
    let Snapshot::Current { r#type: cloned } = &snapshot;
    let Handle::Current(original) = first;
    let Handle::Current(copied) = second;
    require_eq::<Key<u16>>();
    *cloned == original
        && original == copied
        && Key::Current { value: original } == Key::Current { value: copied }
}
