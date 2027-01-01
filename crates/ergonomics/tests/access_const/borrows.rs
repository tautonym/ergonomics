use ergonomics::Access;
use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Access)]
struct Header<'a, const N: usize> {
    #[get(const_fn)]
    bytes: [u8; N],
    #[get(copy, const_fn)]
    label: &'a str,
    #[get(copy, const_fn, name = is_enabled)]
    enabled: bool,
}

const HEADER: Header<'static, 3> = Header {
    bytes: [3, 5, 8],
    label: "const access",
    enabled: true,
};
const BYTES: &[u8; 3] = HEADER.bytes();
const LABEL: &str = HEADER.label();
const ENABLED: bool = HEADER.is_enabled();

#[test]
fn const_borrows_and_copies_evaluate_and_keep_exact_types() {
    assert_eq!(BYTES, &[3, 5, 8]);
    assert_eq!(LABEL, "const access");
    assert_eq!(ENABLED, HEADER.is_enabled());

    let record = Header {
        bytes: [13, 21],
        label: "runtime access",
        enabled: false,
    };
    assert!(std::ptr::eq(record.bytes(), &record.bytes));
    assert_eq!(record.label().as_ptr(), record.label.as_ptr());
    let borrowed: for<'o> fn(&'o Header<'static, 2>) -> &'o [u8; 2] = Header::bytes;
    let copied: fn(&Header<'static, 2>) -> bool = Header::is_enabled;
    assert_eq!(borrowed(&record), &[13, 21]);
    assert!(!copied(&record));
}

#[derive(Access)]
struct Tail<T: ?Sized> {
    #[get(const_fn)]
    value: T,
}

const ARRAY: Tail<[u8; 3]> = Tail { value: [1, 2, 3] };
const SLICE_OWNER: &Tail<[u8]> = &ARRAY;
const SLICE: &[u8] = SLICE_OWNER.value();

const fn borrow_unsized<T: ?Sized>(owner: &Tail<T>) -> &T {
    owner.value()
}

#[test]
fn const_borrowing_supports_unsized_fields_without_copy_bounds() {
    assert_eq!(SLICE, &[1, 2, 3]);
    let owned = Tail {
        value: String::from("move only"),
    };
    assert!(std::ptr::eq(borrow_unsized(&owned), &owned.value));
    let displayed: &Tail<dyn std::fmt::Display> = &owned;
    assert_eq!(borrow_unsized(displayed).to_string(), "move only");
}

#[derive(Access)]
struct DropOwner<'a> {
    #[get(copy, const_fn)]
    id: u8,
    #[get(const_fn)]
    value: String,
    drops: &'a AtomicUsize,
}

impl Drop for DropOwner<'_> {
    fn drop(&mut self) {
        self.drops.fetch_add(1, Ordering::SeqCst);
    }
}

// Borrowed const access must remain valid without Copy on either owner or value.
const fn inspect_drop_owner<'a>(owner: &'a DropOwner<'_>) -> (u8, &'a String) {
    (owner.id(), owner.value())
}

#[test]
fn borrowed_const_access_does_not_consume_or_drop_a_drop_owner() {
    let drops = AtomicUsize::new(0);
    {
        let owner = DropOwner {
            id: 7,
            value: String::from("retained"),
            drops: &drops,
        };
        let (id, value) = inspect_drop_owner(&owner);
        assert_eq!(id, 7);
        assert!(std::ptr::eq(value, &owner.value));
        assert_eq!(drops.load(Ordering::SeqCst), 0);
        assert_eq!(owner.id(), 7);
    }
    assert_eq!(drops.load(Ordering::SeqCst), 1);
}
