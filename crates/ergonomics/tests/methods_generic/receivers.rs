struct Slot<T>(T);

struct Nonclone(String);

#[ergonomics::method]
fn read<T>(slot: &Slot<T>) -> &T {
    &slot.0
}

#[ergonomics::method]
fn read_mut<T>(slot: &mut Slot<T>) -> &mut T {
    &mut slot.0
}

#[ergonomics::method]
fn replace<T>(slot: &mut Slot<T>, value: T) -> T {
    std::mem::replace(&mut slot.0, value)
}

#[ergonomics::method(name = into_value)]
fn finish<T>(slot: Slot<T>) -> T {
    slot.0
}

#[ergonomics::method]
const fn borrowed<T>(slot: &Slot<T>) -> &T {
    &slot.0
}

const READ: &u16 = Slot(17_u16).borrowed();

#[test]
fn shared_generic_receiver_keeps_the_original_borrow_and_no_clone_bound() {
    let slot = Slot(Nonclone(String::from("retained")));
    let method = slot.read();
    let direct = read(&slot);
    assert!(std::ptr::eq(method, direct));
    assert_eq!(method.0.as_ptr(), slot.0 .0.as_ptr());
    let signature: for<'a> fn(&'a Slot<Nonclone>) -> &'a Nonclone = Slot::read;
    assert!(std::ptr::eq(signature(&slot), direct));
}

#[test]
fn mutable_generic_receiver_borrows_the_same_storage() {
    let mut slot = Slot(Nonclone(String::from("first")));
    let address = std::ptr::from_ref(&slot.0);
    let view = slot.read_mut();
    assert_eq!(std::ptr::from_ref(view), address);
    view.0.push_str(" second");
    assert_eq!(read_mut(&mut slot).0, "first second");
}

#[test]
fn replacement_returns_the_original_allocation_without_cloning() {
    let original = Nonclone(String::from("original"));
    let address = original.0.as_ptr();
    let mut slot = Slot(original);
    let displaced = slot.replace(Nonclone(String::from("replacement")));
    assert_eq!(displaced.0.as_ptr(), address);
    assert_eq!(replace(&mut slot, displaced).0, "replacement");
    assert_eq!(slot.0 .0.as_ptr(), address);
}

#[test]
fn consuming_receiver_moves_the_exact_nonclone_value() {
    let value = Nonclone(String::from("owned"));
    let address = value.0.as_ptr();
    let moved = Slot(value).into_value();
    assert_eq!(moved.0.as_ptr(), address);
    let returned = finish(Slot(moved));
    assert_eq!(returned.0.as_ptr(), address);
}

#[test]
fn const_generic_owner_method_remains_const_evaluable() {
    assert_eq!(*READ, 17);
    let slot = Slot(String::from("runtime"));
    assert!(std::ptr::eq(slot.borrowed(), borrowed(&slot)));
}

mod qualified {
    pub(super) struct Owner<T>(pub(super) T);
}

#[ergonomics::method]
fn qualified_read<T>(owner: &self::qualified::Owner<T>) -> &T {
    &owner.0
}

#[test]
fn qualified_nominal_path_keeps_its_owner_type() {
    let owner = qualified::Owner(Nonclone(String::from("qualified")));
    assert!(std::ptr::eq(owner.qualified_read(), qualified_read(&owner)));
}

#[ergonomics::method]
const fn borrowed_mut<T>(slot: &mut Slot<T>) -> &mut T {
    &mut slot.0
}

const MUTATED: u8 = {
    let mut slot = Slot(13_u8);
    *slot.borrowed_mut() = 21;
    slot.0
};

#[test]
fn mutable_generic_owner_method_remains_const_evaluable() {
    assert_eq!(MUTATED, 21);
    let mut slot = Slot(String::from("runtime"));
    slot.borrowed_mut().push_str(" method");
    borrowed_mut(&mut slot).push_str(" function");
    assert_eq!(slot.0, "runtime method function");
}

struct ConstBuffer<const N: usize>([u8; N]);

#[ergonomics::method]
const fn into_bytes<const N: usize>(buffer: ConstBuffer<N>) -> [u8; N] {
    buffer.0
}

const CONSUMED: [u8; 2] = ConstBuffer([5, 8]).into_bytes();

#[test]
fn consuming_const_generic_owner_method_remains_const_evaluable() {
    assert_eq!(CONSUMED, [5, 8]);
    assert_eq!(
        ConstBuffer([13]).into_bytes(),
        into_bytes(ConstBuffer([13]))
    );
}
