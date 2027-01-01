use super::require_ordered;
use std::cmp::Ordering;

#[derive(ergonomics::PartialEq, ergonomics::Eq, ergonomics::PartialOrd, ergonomics::Ord)]
struct Unit;

#[derive(ergonomics::PartialEq, ergonomics::Eq, ergonomics::PartialOrd, ergonomics::Ord)]
struct EmptyNamed {}

#[derive(ergonomics::PartialEq, ergonomics::Eq, ergonomics::PartialOrd, ergonomics::Ord)]
struct EmptyTuple();

#[derive(ergonomics::PartialEq, ergonomics::Eq, ergonomics::PartialOrd, ergonomics::Ord)]
enum Never {}

#[derive(ergonomics::PartialEq, ergonomics::Eq, ergonomics::PartialOrd, ergonomics::Ord)]
enum Single {
    Ready,
}

#[test]
fn empty_shapes_and_single_variants_keep_ordinary_ordering_traits() {
    require_ordered::<Never>();
    assert_eq!(Unit.cmp(&Unit), Ordering::Equal);
    assert_eq!(EmptyNamed {}.cmp(&EmptyNamed {}), Ordering::Equal);
    assert_eq!(EmptyTuple().cmp(&EmptyTuple()), Ordering::Equal);
    assert_eq!(Single::Ready.cmp(&Single::Ready), Ordering::Equal);
    assert_eq!(Unit.partial_cmp(&Unit), Some(Ordering::Equal));
}

#[derive(ergonomics::PartialEq, ergonomics::Eq, ergonomics::PartialOrd, ergonomics::Ord)]
#[partial_eq(bound(T: PartialEq))]
#[eq(bound(T: Eq))]
#[partial_ord(bound(T: PartialOrd))]
#[ord(bound(T: Ord))]
struct Node<T> {
    value: T,
    next: Option<Box<Self>>,
}

#[test]
fn explicit_bound_overrides_support_recursive_owner_fields() {
    let left = Node {
        value: 1,
        next: Some(Box::new(Node {
            value: 2,
            next: None,
        })),
    };
    let right = Node {
        value: 1,
        next: Some(Box::new(Node {
            value: 3,
            next: None,
        })),
    };
    assert_eq!(left.cmp(&right), Ordering::Less);
    assert_eq!(left.partial_cmp(&right), Some(Ordering::Less));
}
