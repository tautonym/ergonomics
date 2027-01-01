use ergonomics::Access;

#[derive(Clone, Copy, Access)]
struct Coordinates {
    #[get(copy, const_fn, receiver = self)]
    x: i32,
    #[get(copy, receiver = self)]
    y: i32,
    #[get(copy)]
    legacy: i32,
}

const ORIGIN_X: i32 = Coordinates {
    x: 3,
    y: 5,
    legacy: 8,
}
.x();

#[test]
fn receiver_selection_is_visible_in_ufcs_function_types() {
    assert_eq!(ORIGIN_X, 3);
    let by_value: fn(Coordinates) -> i32 = Coordinates::x;
    let runtime_by_value: fn(Coordinates) -> i32 = Coordinates::y;
    let legacy_borrow: fn(&Coordinates) -> i32 = Coordinates::legacy;
    let owner = Coordinates {
        x: 13,
        y: 21,
        legacy: 34,
    };
    assert_eq!(by_value(owner), 13);
    assert_eq!(runtime_by_value(owner), 21);
    assert_eq!(legacy_borrow(&owner), 34);
    assert_eq!((owner.x(), owner.y(), owner.legacy()), (13, 21, 34));
}

#[derive(Copy)]
struct CopyField(u8);

// A selected copy operation must not invoke either custom Clone implementation.
#[allow(clippy::non_canonical_clone_impl)]
impl Clone for CopyField {
    fn clone(&self) -> Self {
        panic!("copy getter cloned its field")
    }
}

#[derive(Copy, Access)]
struct CopyOwner {
    #[get(copy, const_fn, receiver = self)]
    value: CopyField,
}

#[allow(clippy::non_canonical_clone_impl)]
impl Clone for CopyOwner {
    fn clone(&self) -> Self {
        panic!("copy getter cloned its owner")
    }
}

const COPIED_VALUE: u8 = CopyOwner {
    value: CopyField(42),
}
.value()
.0;

#[test]
fn by_value_copy_getters_never_call_clone_on_the_owner_or_field() {
    assert_eq!(COPIED_VALUE, 42);
    let owner = CopyOwner {
        value: CopyField(7),
    };
    assert_eq!(owner.value().0, 7);
    assert_eq!(owner.value().0, 7);
    assert_eq!(owner.value.0, 7);
}

#[derive(Clone, Copy, Access)]
struct Combined {
    #[get(copy, const_fn, receiver = self, name = read)]
    #[into(name = extract)]
    value: u8,
}

#[test]
fn existing_projections_still_coexist_with_the_new_getter() {
    let owner = Combined { value: 11 };
    let read: fn(Combined) -> u8 = Combined::read;
    let extract: fn(Combined) -> u8 = Combined::extract;
    assert_eq!(read(owner), 11);
    assert_eq!(extract(owner), 11);
    assert_eq!(owner.value, 11);
}
