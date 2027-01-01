#![deny(warnings)]
#![forbid(unsafe_code)]

use core::marker::PhantomData;

fn clone_value<T: Clone>(value: &T) -> T {
    value.clone()
}

fn require_eq<T: Eq + ?Sized>() {}

trait OwnerItem {
    type Item;
}

trait CloneItem: Clone {}
impl CloneItem for u16 {}

trait CopyItem: Copy {}
impl CopyItem for u16 {}

trait EqualItem: Eq {}
impl EqualItem for u16 {}

// Each capability is named only by its own bound override. Self must keep
// denoting Projected<T> wherever the generated predicates are checked.
#[derive(ergonomics::Clone, ergonomics::Copy, PartialEq, ergonomics::Eq)]
#[clone(bound(<Self as OwnerItem>::Item: CloneItem))]
#[copy(bound(<Self as OwnerItem>::Item: CopyItem))]
#[eq(bound(<Self as OwnerItem>::Item: EqualItem))]
struct Projected<T>(T);

impl<T> OwnerItem for Projected<T> {
    type Item = T;
}

#[test]
fn self_associated_predicates_retain_the_actual_owner() {
    let original = Projected(37_u16);
    let copied = original;
    let cloned = clone_value(&original);
    require_eq::<Projected<u16>>();
    assert!(original == copied);
    assert_eq!((original.0, copied.0, cloned.0), (37, 37, 37));
}

macro_rules! owner_item {
    () => {
        <Self as OwnerItem>::Item
    };
}

trait MacroCloneItem: Clone {}
impl MacroCloneItem for String {}

#[derive(ergonomics::Clone)]
#[clone(bound(owner_item!(): MacroCloneItem))]
struct MacroProjected<T>(T);

impl<T> OwnerItem for MacroProjected<T> {
    type Item = T;
}

#[test]
fn self_inside_a_type_macro_is_resolved_in_the_owner_impl() {
    let original = MacroProjected(String::from("owner context"));
    let cloned = clone_value(&original);
    assert_eq!(cloned.0, original.0);
    assert_ne!(cloned.0.as_ptr(), original.0.as_ptr());
}

trait CloneBorrow<'a> {}
impl<'a, T: ?Sized> CloneBorrow<'a> for &'a T {}

trait CopyBorrow<'a> {}
impl<'a, T: ?Sized> CopyBorrow<'a> for &'a T {}

#[derive(ergonomics::Clone, ergonomics::Copy)]
#[clone(bound(for<'borrow> &'borrow T: CloneBorrow<'borrow>))]
#[copy(bound(for<'borrow> &'borrow T: CopyBorrow<'borrow>))]
struct Borrowed<'a, T: ?Sized>(&'a T);

struct NotClone {
    value: String,
}

#[test]
fn higher_ranked_borrows_do_not_add_owned_or_static_requirements() {
    let payload = NotClone {
        value: String::from("local borrow"),
    };
    let original = Borrowed(&payload);
    let copied = original;
    let cloned = clone_value(&original);
    assert_eq!(cloned.0.value, "local borrow");
    assert!(core::ptr::eq(original.0, copied.0));
    assert!(core::ptr::eq(original.0, cloned.0));

    let text = String::from("unsized borrow");
    let original = Borrowed::<str>(&text);
    let copied = original;
    let cloned = clone_value(&original);
    assert_eq!(cloned.0, "unsized borrow");
    assert!(core::ptr::eq(original.0, copied.0));
    assert!(core::ptr::eq(original.0, cloned.0));
}

trait CloneBuffer<'a, const N: usize>: Clone {
    type Item;
}

impl<'a, const N: usize> CloneBuffer<'a, N> for &'a [u8; N] {
    type Item = u8;
}

trait CopyBuffer<'a, const N: usize>: Copy {
    type Item;
}

impl<'a, const N: usize> CopyBuffer<'a, N> for &'a [u8; N] {
    type Item = u8;
}

trait EqualBuffer<'a, const N: usize>: Eq {
    type Item;
}

impl<'a, const N: usize> EqualBuffer<'a, N> for &'a [u8; N] {
    type Item = u8;
}

#[derive(ergonomics::Clone, ergonomics::Copy, PartialEq, ergonomics::Eq)]
#[clone(bound(T: CloneBuffer<'a, N, Item = u8>))]
#[copy(bound(T: CopyBuffer<'a, N, Item = u8>))]
#[eq(bound(T: EqualBuffer<'a, N, Item = u8>))]
struct Window<'a, T = &'a [u8; 3], const N: usize = 3>(T, PhantomData<&'a [u8; N]>);

#[test]
fn lifetime_const_and_associated_bindings_keep_generic_defaults() {
    let bytes = [2, 5, 8];
    let original: Window<'_> = Window(&bytes, PhantomData);
    let copied = original;
    let cloned = clone_value(&original);
    require_eq::<Window<'_>>();
    assert!(original == copied);
    assert!(original == cloned);
    assert_eq!(cloned.0, &[2, 5, 8]);
    assert!(core::ptr::eq(original.0, cloned.0));

    let larger = [1, 3, 5, 7];
    let explicit = Window::<_, 4>(&larger, PhantomData);
    assert_eq!(clone_value(&explicit).0, &[1, 3, 5, 7]);
}

trait RecursiveClonePolicy {}
trait RecursiveEqualityPolicy {}

// The marker deliberately has neither Clone nor Eq. The actual fields
// determine those operations; the capabilities only select the impls.
struct NotAValue;
impl RecursiveClonePolicy for NotAValue {}
impl RecursiveEqualityPolicy for NotAValue {}

#[derive(ergonomics::Clone, ergonomics::PartialEq, ergonomics::Eq)]
#[clone(bound(T: RecursiveClonePolicy))]
#[partial_eq(bound())]
#[eq(bound(T: RecursiveEqualityPolicy))]
enum Chain<T> {
    End(PhantomData<T>),
    Link { value: u8, next: Box<Self> },
}

#[test]
fn recursive_self_uses_the_public_impl_without_marker_field_bounds() {
    let original = Chain::<NotAValue>::Link {
        value: 17,
        next: Box::new(Chain::End(PhantomData)),
    };
    let cloned = clone_value(&original);
    require_eq::<Chain<NotAValue>>();
    assert!(original == cloned);
    match (&original, &cloned) {
        (
            Chain::Link {
                value: original_value,
                next: original_next,
            },
            Chain::Link {
                value: cloned_value,
                next: cloned_next,
            },
        ) => {
            assert_eq!((*original_value, *cloned_value), (17, 17));
            assert!(!core::ptr::eq(original_next.as_ref(), cloned_next.as_ref()));
        }
        _ => panic!("cloning must preserve the selected variant"),
    }
}

trait EqualSlice: Eq {}
impl EqualSlice for [u8] {}
impl<const N: usize> EqualSlice for [u8; N] {}

#[derive(ergonomics::PartialEq, ergonomics::Eq)]
#[eq(bound(T: EqualSlice))]
struct SliceTail<T: ?Sized>(T);

#[test]
fn an_eq_override_does_not_require_an_unsized_owner_to_be_sized() {
    let left = SliceTail([1_u8, 2, 3]);
    let right = SliceTail([1_u8, 2, 3]);
    let other = SliceTail([1_u8, 2, 4]);
    let left: &SliceTail<[u8]> = &left;
    let right: &SliceTail<[u8]> = &right;
    let other: &SliceTail<[u8]> = &other;
    require_eq::<SliceTail<[u8]>>();
    assert!(left == right);
    assert!(left != other);
    assert_eq!(&left.0, &[1, 2, 3]);
}
