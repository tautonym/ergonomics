//! Independent consumer checks for inferred and explicitly selected bounds.

use std::marker::PhantomData;

trait ItemSource {
    type Item;
}

struct TextSource;

impl ItemSource for TextSource {
    type Item = String;
}

#[derive(ergonomics::Clone)]
#[clone(bound(T::Item: Clone))]
struct Chain<T>
where
    T: ItemSource,
{
    item: T::Item,
    next: Option<Box<Self>>,
}

#[test]
fn replacing_inferred_bounds_preserves_authored_where_clauses_and_recursive_self() {
    // TextSource itself deliberately has no Clone implementation. The selected
    // item bound is sufficient, while the original ItemSource bound remains
    // necessary to name the associated type and the constructed Chain<T>.
    let original = Chain::<TextSource> {
        item: String::from("first"),
        next: Some(Box::new(Chain {
            item: String::from("second"),
            next: None,
        })),
    };
    let copied = original.clone();

    assert_eq!(copied.item, "first");
    assert_ne!(copied.item.as_ptr(), original.item.as_ptr());
    let original_next = original.next.as_deref().expect("original child");
    let copied_next = copied.next.as_deref().expect("cloned child");
    assert_eq!(copied_next.item, "second");
    assert_ne!(copied_next.item.as_ptr(), original_next.item.as_ptr());
    assert!(!std::ptr::eq(copied_next, original_next));
    assert!(copied_next.next.is_none());
}

#[derive(Clone, ergonomics::Copy)]
struct ExistingClone<'a, T>(&'a T);

fn require_copy<T: Copy>(_: T) {}

#[test]
fn copy_respects_the_conditions_of_an_independently_derived_clone() {
    // Standard Clone places T: Clone on this reference wrapper. String is
    // Clone but not Copy; the new Copy implementation must depend on the
    // actual reference field and the owner's existing Clone implementation.
    let text = String::from("shared");
    let original = ExistingClone(&text);
    let copied = original;
    require_copy(original);

    assert!(std::ptr::eq(original.0, &text));
    assert!(std::ptr::eq(copied.0, &text));
}

struct Product(u8);

#[derive(ergonomics::Clone, ergonomics::Copy)]
struct Factory<T> {
    create: fn() -> T,
    marker: PhantomData<T>,
}

fn product() -> Product {
    Product(7)
}

#[test]
fn function_pointers_and_phantom_tags_do_not_require_their_result_type_to_clone() {
    let original = Factory {
        create: product,
        marker: PhantomData,
    };
    let copied = original;
    require_copy(original);

    assert_eq!((original.create)().0, 7);
    assert_eq!((copied.create)().0, 7);
}
