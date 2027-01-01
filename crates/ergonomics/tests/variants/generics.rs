use super::Resource;
use ergonomics::Variants;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

#[derive(Variants)]
enum BorrowedEvent<'a> {
    #[variant(as_ref, try_into)]
    Label(&'a str),
}

#[test]
fn borrowed_reference_fields_keep_exact_types_and_owned_extraction_keeps_the_reference() {
    let text = String::from("borrowed");
    let retained = {
        let event = BorrowedEvent::Label(text.as_str());
        let view: &&str = event.as_label().expect("borrowed reference field");
        assert_eq!(*view, "borrowed");
        let Ok(label) = event.try_into_label() else {
            panic!("label extraction");
        };
        label
    };
    assert_eq!(retained.as_ptr(), text.as_ptr());
}

#[derive(Variants)]
enum GenericEvent<'a, T: ?Sized, const N: usize>
where
    T: AsRef<[u8]>,
{
    #[variant(is, as_ref, try_into)]
    Data { source: &'a T, bytes: &'a [u8; N] },
    #[variant(is)]
    Idle,
}

#[test]
fn lifetimes_const_generics_where_clauses_and_unsized_referents_are_preserved() {
    let source = vec![8u8, 9];
    let bytes = [1u8, 2, 3];
    let event: GenericEvent<'_, [u8], 3> = GenericEvent::Data {
        source: source.as_slice(),
        bytes: &bytes,
    };
    assert!(event.is_data());
    let (source_view, bytes_view): (&&[u8], &&[u8; 3]) = event.as_data().expect("data");
    assert!(std::ptr::eq(*source_view, source.as_slice()));
    assert!(std::ptr::eq(*bytes_view, &bytes));
    let Ok((retained_source, retained_bytes)) = event.try_into_data() else {
        panic!("generic extraction");
    };
    assert_eq!(retained_source, [8, 9]);
    assert_eq!(retained_bytes, &[1, 2, 3]);
    let idle: GenericEvent<'_, [u8], 3> = GenericEvent::Idle;
    assert!(idle.is_idle());
}

trait Source {
    type Value;
}

struct ResourceSource;

impl Source for ResourceSource {
    type Value = Resource;
}

#[derive(Variants)]
enum AssociatedEvent<T: Source> {
    #[variant(is, as_ref, try_into)]
    Value(T::Value),
}

#[test]
fn associated_payload_types_do_not_acquire_copy_clone_or_debug_requirements() {
    let drops = Arc::new(AtomicUsize::new(0));
    let event = AssociatedEvent::<ResourceSource>::Value(Resource {
        value: Box::new(5),
        drops: Arc::clone(&drops),
    });
    assert!(event.is_value());
    assert_eq!(*event.as_value().expect("associated view").value, 5);
    let Ok(value) = event.try_into_value() else {
        panic!("associated payload");
    };
    assert_eq!(drops.load(Ordering::SeqCst), 0);
    drop(value);
    assert_eq!(drops.load(Ordering::SeqCst), 1);
}

#[derive(Variants)]
enum Tree<T> {
    #[variant(is, as_ref, try_into)]
    Leaf(T),
    #[variant(is, as_ref, try_into)]
    Branch { left: Box<Self>, right: Box<Self> },
}

#[test]
fn recursive_self_payloads_keep_the_original_enum_type() {
    let tree = Tree::Branch {
        left: Box::new(Tree::Leaf(1u8)),
        right: Box::new(Tree::Leaf(2u8)),
    };
    assert!(tree.is_branch());
    let (left, right) = tree.as_branch().expect("branch view");
    assert!(left.is_leaf());
    assert_eq!(left.as_leaf(), Some(&1));
    assert_eq!(right.as_leaf(), Some(&2));
    let Ok((left, right)) = tree.try_into_branch() else {
        panic!("branch payloads");
    };
    let Ok(first) = (*left).try_into_leaf() else {
        panic!("left leaf");
    };
    let Ok(second) = (*right).try_into_leaf() else {
        panic!("right leaf");
    };
    assert_eq!((first, second), (1, 2));
}
