use ergonomics::Access;

struct MoveOnly(u8);

#[derive(Access)]
struct Generic<T> {
    #[get(option_deref)]
    #[into]
    value: Option<T>,
    #[get(copy)]
    attempts: u8,
}

#[test]
fn deref_bound_is_local_to_the_selected_getter() {
    let record = Generic {
        value: Some(MoveOnly(7)),
        attempts: 3,
    };
    assert_eq!(record.attempts(), 3);
    assert_eq!(record.into_value().unwrap().0, 7);

    let viewed = Generic {
        value: Some(String::from("ready")),
        attempts: 4,
    };
    assert_eq!(viewed.value(), Some("ready"));
    assert_eq!(viewed.attempts(), 4);
    assert_eq!(viewed.into_value().unwrap(), "ready");
}

trait Schema {
    type Value;
}

struct OpaqueSchema;

impl Schema for OpaqueSchema {
    type Value = MoveOnly;
}

#[derive(Access)]
struct Associated<S: Schema> {
    #[get(option_ref)]
    #[into]
    value: Option<S::Value>,
}

#[test]
fn associated_values_need_no_clone_copy_or_debug_bounds() {
    let record = Associated::<OpaqueSchema> {
        value: Some(MoveOnly(9)),
    };
    let value: Option<&MoveOnly> = record.value();
    assert!(core::ptr::eq(
        value.unwrap(),
        record.value.as_ref().unwrap()
    ));
    assert_eq!(record.into_value().unwrap().0, 9);
}

#[derive(Access)]
struct UnsizedTargets<'a, T: ?Sized, const N: usize> {
    #[get(option_deref)]
    shared: Option<&'a T>,
    #[get(option_ref)]
    array: Option<[u8; N]>,
}

#[test]
fn unsized_targets_and_const_generics_preserve_the_declared_shape() {
    let text: UnsizedTargets<'_, str, 3> = UnsizedTargets {
        shared: Some("text"),
        array: Some([1, 2, 3]),
    };
    let slice: UnsizedTargets<'_, [u8], 0> = UnsizedTargets {
        shared: Some(&[4, 5]),
        array: None,
    };
    assert_eq!(text.shared(), Some("text"));
    assert_eq!(text.array(), Some(&[1, 2, 3]));
    assert_eq!(slice.shared(), Some([4, 5].as_slice()));
    assert_eq!(slice.array(), None);
}

type Maybe<T> = Option<T>;

#[derive(Access)]
struct ExistingAlias<T> {
    #[get]
    #[into]
    value: Maybe<T>,
}

#[test]
fn exact_borrows_and_owned_projections_still_accept_option_aliases() {
    let record = ExistingAlias {
        value: Some(MoveOnly(5)),
    };
    let value: &Maybe<MoveOnly> = record.value();
    assert!(core::ptr::eq(value, &record.value));
    assert_eq!(record.into_value().unwrap().0, 5);
}

#[test]
fn deref_views_apply_one_dereference_and_keep_mutable_references_shared() {
    let text = String::from("one layer");
    let owner = Generic {
        value: Some(&text),
        attempts: 1,
    };
    let target: Option<&String> = owner.value();
    assert!(core::ptr::eq(target.unwrap(), &text));

    let mut number = 9;
    let owner = Generic {
        value: Some(&mut number),
        attempts: 1,
    };
    let shared: Option<&u8> = owner.value();
    assert_eq!(shared, Some(&9));
}
