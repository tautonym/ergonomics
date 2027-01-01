use std::cmp::Ordering;
use std::marker::PhantomData;

#[derive(ergonomics::PartialOrd)]
#[partial_ord(bound())]
struct ManualEquality(u16);

impl PartialEq for ManualEquality {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

// This deliberately exercises the independent Ord frontend. The authored
// PartialOrd delegates to cmp, so the two implementations agree by definition.
#[allow(clippy::derive_ord_xor_partial_ord)]
mod manual_prerequisites {
    use super::Ordering;

    #[derive(ergonomics::Ord)]
    #[ord(bound())]
    pub struct ManualPrerequisites(pub u16);

    impl PartialEq for ManualPrerequisites {
        fn eq(&self, other: &Self) -> bool {
            self.0 == other.0
        }
    }

    impl Eq for ManualPrerequisites {}

    impl PartialOrd for ManualPrerequisites {
        fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
            Some(self.cmp(other))
        }
    }
}

#[test]
fn each_ordering_derive_can_use_independently_implemented_prerequisites() {
    use manual_prerequisites::ManualPrerequisites;

    assert!(ManualEquality(1) < ManualEquality(2));
    assert_eq!(
        ManualPrerequisites(2).cmp(&ManualPrerequisites(1)),
        Ordering::Greater
    );
    assert_eq!(
        ManualPrerequisites(1).partial_cmp(&ManualPrerequisites(1)),
        Some(Ordering::Equal)
    );
}

struct InherentMethods(u8);

impl InherentMethods {
    fn cmp(&self, _: &Self) -> Ordering {
        Ordering::Greater
    }

    fn partial_cmp(&self, _: &Self) -> Option<Ordering> {
        None
    }
}

impl PartialEq for InherentMethods {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

impl Eq for InherentMethods {}

impl PartialOrd for InherentMethods {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(::core::cmp::Ord::cmp(self, other))
    }
}

impl Ord for InherentMethods {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.cmp(&other.0)
    }
}

#[derive(ergonomics::PartialEq, ergonomics::Eq, ergonomics::PartialOrd, ergonomics::Ord)]
struct UsesTraits(InherentMethods);

#[test]
fn inherent_field_methods_cannot_replace_trait_operations() {
    let left = UsesTraits(InherentMethods(1));
    let right = UsesTraits(InherentMethods(2));
    assert_eq!(left.0.cmp(&right.0), Ordering::Greater);
    assert_eq!(left.0.partial_cmp(&right.0), None);
    assert_eq!(left.cmp(&right), Ordering::Less);
    assert_eq!(left.partial_cmp(&right), Some(Ordering::Less));
}

mod shadowed {
    pub struct PartialEq;
    pub struct Eq;
    pub struct PartialOrd;
    pub struct Ord;
    pub struct Ordering;
    pub struct Option;

    #[derive(ergonomics::PartialEq, ergonomics::Eq, ergonomics::PartialOrd, ergonomics::Ord)]
    pub struct Raw {
        pub r#type: u8,
        pub r#match: core::marker::PhantomData<(PartialEq, Eq, PartialOrd, Ord, Ordering, Option)>,
    }
}

#[test]
fn raw_fields_and_shadowed_names_keep_core_trait_identity() {
    let left = shadowed::Raw {
        r#type: 1,
        r#match: PhantomData,
    };
    let right = shadowed::Raw {
        r#type: 2,
        r#match: PhantomData,
    };
    assert_eq!(left.partial_cmp(&right), Some(Ordering::Less));
    assert_eq!(left.cmp(&right), Ordering::Less);
}
