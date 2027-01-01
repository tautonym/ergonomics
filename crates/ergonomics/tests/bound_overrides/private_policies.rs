use super::{clone_value, hash_of, require_eq};
use std::collections::{BTreeMap, HashMap};

mod library_api {
    trait KeyPolicy: Clone + Copy + Eq + Ord + core::hash::Hash {}
    impl KeyPolicy for u64 {}

    #[derive(
        ergonomics::Clone,
        ergonomics::Copy,
        ergonomics::PartialEq,
        ergonomics::Eq,
        ergonomics::Hash,
        ergonomics::PartialOrd,
        ergonomics::Ord,
    )]
    #[clone(bound(T: KeyPolicy))]
    #[copy(bound(T: KeyPolicy))]
    #[partial_eq(bound(T: KeyPolicy))]
    #[eq(bound(T: KeyPolicy))]
    #[hash(bound(T: KeyPolicy))]
    #[partial_ord(bound(T: KeyPolicy))]
    #[ord(bound(T: KeyPolicy))]
    pub struct Ticket<T>(T);

    impl<T> Ticket<T> {
        pub fn new(value: T) -> Self {
            Self(value)
        }

        pub fn value(&self) -> &T {
            &self.0
        }
    }
}

#[test]
fn public_types_can_keep_their_capability_policy_private() {
    let first = library_api::Ticket::new(20_u64);
    let next = library_api::Ticket::new(30_u64);
    let sorted = BTreeMap::from([(first, "first"), (next, "next")]);
    let replay: Vec<_> = sorted
        .range(library_api::Ticket::new(20)..)
        .map(|(key, value)| (*key.value(), *value))
        .collect();
    assert_eq!(replay, [(20, "first"), (30, "next")]);

    let lookup = clone_value(&first);
    let hashed = HashMap::from([(first, "found")]);
    assert_eq!(hashed.get(&lookup), Some(&"found"));
}

trait ManualClonePolicy: Copy {}
impl<T: Copy> ManualClonePolicy for T {}

#[derive(ergonomics::Copy)]
#[copy(bound(T: ManualClonePolicy))]
struct AuthoredClone<T>(T);

impl<T: Copy> Clone for AuthoredClone<T> {
    fn clone(&self) -> Self {
        *self
    }
}

trait ManualEqualityPolicy: Eq {}
impl<T: Eq> ManualEqualityPolicy for T {}

#[derive(ergonomics::Eq)]
#[eq(bound(T: ManualEqualityPolicy))]
struct AuthoredEquality<T>(T);

impl<T: PartialEq> PartialEq for AuthoredEquality<T> {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

#[test]
fn marker_derives_can_retain_independently_authored_prerequisites() {
    let first = AuthoredClone(43_u8);
    let second = first;
    assert_eq!((first.0, second.0), (43, 43));
    require_eq::<AuthoredEquality<u8>>();
    assert!(AuthoredEquality(3_u8) == AuthoredEquality(3));
}

#[forbid(dead_code)]
mod forbid_without_custom_predicates {
    #[derive(
        ergonomics::Clone,
        ergonomics::Copy,
        ergonomics::PartialEq,
        ergonomics::Eq,
        ergonomics::Hash,
        ergonomics::PartialOrd,
        ergonomics::Ord,
    )]
    struct Inferred(u8);

    #[derive(
        ergonomics::Clone,
        ergonomics::Copy,
        ergonomics::PartialEq,
        ergonomics::Eq,
        ergonomics::Hash,
        ergonomics::PartialOrd,
        ergonomics::Ord,
    )]
    #[clone(bound())]
    #[copy(bound())]
    #[eq(bound())]
    struct EmptyOverrides(u8);

    pub(super) fn exercise() {
        let inferred = Inferred(3);
        let copied = inferred;
        let cloned = super::clone_value(&inferred);
        assert_eq!((inferred.0, copied.0, cloned.0), (3, 3, 3));
        assert_eq!(inferred.cmp(&copied), core::cmp::Ordering::Equal);
        assert_eq!(super::hash_of(&inferred), super::hash_of(&copied));

        let explicit = EmptyOverrides(5);
        let copied = explicit;
        let cloned = super::clone_value(&explicit);
        assert_eq!((explicit.0, copied.0, cloned.0), (5, 5, 5));
        assert_eq!(explicit.cmp(&copied), core::cmp::Ordering::Equal);
        assert_eq!(super::hash_of(&explicit), super::hash_of(&copied));
    }
}

#[test]
fn inferred_and_empty_override_forms_still_support_forbid_dead_code() {
    forbid_without_custom_predicates::exercise();
}
