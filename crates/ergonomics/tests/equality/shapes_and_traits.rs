use super::{hash_writes, RecordingHasher};
use std::hash::{Hash, Hasher};

#[derive(ergonomics::PartialEq)]
struct Measurement(f64);

#[test]
fn partial_equality_retains_nan_and_default_inequality_behavior() {
    let first = Measurement(f64::NAN);
    let second = Measurement(f64::NAN);
    assert!(!PartialEq::eq(&first, &second));
    assert!(PartialEq::ne(&first, &second));
    assert!(Measurement(3.0) == Measurement(3.0));
}

#[derive(ergonomics::PartialEq, ergonomics::Eq, ergonomics::Hash)]
struct Unit;

#[derive(ergonomics::PartialEq, ergonomics::Eq, ergonomics::Hash)]
struct EmptyNamed {}

#[derive(ergonomics::PartialEq, ergonomics::Eq, ergonomics::Hash)]
struct EmptyTuple();

#[derive(ergonomics::PartialEq, ergonomics::Eq, ergonomics::Hash)]
enum Never {}

#[derive(ergonomics::PartialEq, ergonomics::Eq, ergonomics::Hash)]
enum Single {
    Ready,
}

fn require_key<T: Eq + Hash + ?Sized>() {}

#[test]
fn empty_shapes_and_a_single_variant_have_the_selected_traits() {
    require_key::<Unit>();
    require_key::<EmptyNamed>();
    require_key::<EmptyTuple>();
    require_key::<Never>();
    require_key::<Single>();
    assert!(Unit == Unit);
    assert!(EmptyNamed {} == EmptyNamed {});
    assert!(EmptyTuple() == EmptyTuple());
    assert!(Single::Ready == Single::Ready);
    assert!(hash_writes(&Unit).is_empty());
    assert!(hash_writes(&EmptyNamed {}).is_empty());
    assert!(hash_writes(&EmptyTuple()).is_empty());
}

struct HashOnly(u8);

impl Hash for HashOnly {
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_u8(self.0);
    }
}

#[derive(ergonomics::Hash)]
struct Independent<Hasher>(Hasher);

#[test]
fn hashing_has_no_equality_clone_or_copy_prerequisite() {
    let value = Independent(HashOnly(7));
    assert_eq!(hash_writes(&value), [vec![7]]);
}

struct InherentMethods(u8);

impl InherentMethods {
    fn eq(&self, _: &Self) -> bool {
        false
    }

    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_u8(99);
    }
}

impl PartialEq for InherentMethods {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

impl Eq for InherentMethods {}

impl Hash for InherentMethods {
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_u8(self.0);
    }
}

#[derive(ergonomics::PartialEq, ergonomics::Eq, ergonomics::Hash)]
struct UsesTraits(InherentMethods);

#[test]
fn inherent_field_methods_cannot_replace_standard_trait_operations() {
    let left = UsesTraits(InherentMethods(7));
    let right = UsesTraits(InherentMethods(7));
    assert!(!left.0.eq(&right.0));
    let mut inherent = RecordingHasher::default();
    left.0.hash(&mut inherent);
    assert_eq!(inherent.writes, [vec![99]]);

    assert!(left == right);
    assert_eq!(hash_writes(&left), [vec![7]]);
}
