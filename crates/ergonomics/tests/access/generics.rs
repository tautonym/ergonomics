use super::MoveOnly;
use ergonomics::Access;
use std::ops::Deref;
use std::sync::Arc;

trait Identified {
    fn id(&self) -> u8;
}

impl Identified for MoveOnly {
    fn id(&self) -> u8 {
        self.0
    }
}

#[derive(Access)]
struct GenericRecord<'a, T, const N: usize>
where
    T: Identified,
{
    #[get]
    #[into]
    value: T,
    #[get(copy)]
    name: &'a str,
    #[get]
    bytes: [u8; N],
}

#[test]
fn lifetime_const_and_where_parameters_remain_available() {
    let name = String::from("generic");
    let record = GenericRecord {
        value: MoveOnly(5),
        name: &name,
        bytes: [1; 4],
    };
    assert_eq!(record.value().id(), 5);
    assert_eq!(record.name(), "generic");
    let bytes: &[u8; 4] = record.bytes();
    assert_eq!(bytes, &[1; 4]);
    assert_eq!(record.into_value().id(), 5);
}

trait Source {
    type Value;
}

struct MoveOnlySource;

impl Source for MoveOnlySource {
    type Value = MoveOnly;
}

#[derive(Access)]
struct AssociatedRecord<T: Source> {
    #[get]
    #[into]
    value: T::Value,
    #[get(clone)]
    shared: Arc<T::Value>,
}

#[test]
fn associated_field_types_use_their_own_trait_contracts() {
    let record = AssociatedRecord::<MoveOnlySource> {
        value: MoveOnly(6),
        shared: Arc::new(MoveOnly(7)),
    };
    assert_eq!(record.value().0, 6);
    let shared = record.clone_shared();
    assert!(Arc::ptr_eq(&shared, &record.shared));
    assert_eq!(shared.0, 7);
    assert_eq!(record.into_value().0, 6);
}

#[derive(Access)]
struct Tail<T: ?Sized> {
    #[get]
    #[into]
    value: T,
}

#[test]
fn unsized_fields_can_be_borrowed_and_sized_instantiations_can_be_consumed() {
    let sized = Tail { value: [1u8, 2, 3] };
    let slice: &Tail<[u8]> = &sized;
    assert_eq!(slice.value(), [1, 2, 3]);

    let displayed = Tail { value: 7u8 };
    let dynamic: &Tail<dyn std::fmt::Display> = &displayed;
    assert_eq!(dynamic.value().to_string(), "7");
    assert_eq!(Tail { value: MoveOnly(8) }.into_value().0, 8);
}

#[derive(Access)]
struct DerefTail<T: ?Sized> {
    #[get(deref)]
    value: T,
}

#[test]
fn deref_views_can_borrow_an_unsized_stored_trait_object() {
    let record = DerefTail {
        value: String::from("dynamic"),
    };
    let dynamic: &DerefTail<dyn Deref<Target = str>> = &record;
    let view: &str = dynamic.value();
    assert_eq!(view, "dynamic");
    assert_eq!(view.as_ptr(), record.value.as_ptr());
}

#[derive(Access)]
struct Node<T> {
    #[get]
    value: T,
    #[get]
    #[into]
    next: Option<Box<Self>>,
}

#[test]
fn recursive_self_field_types_keep_the_original_owner() {
    let root = Node {
        value: MoveOnly(1),
        next: Some(Box::new(Node {
            value: MoveOnly(2),
            next: None,
        })),
    };
    assert_eq!(root.value().0, 1);
    assert_eq!(root.next().as_ref().expect("next node").value().0, 2);
    let next = root.into_next().expect("next node");
    assert_eq!(next.value().0, 2);
    assert!(next.next().is_none());
}
