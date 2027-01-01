use std::cell::Cell;
use std::rc::Rc;

struct TextFields {
    name: String,
    bytes: Vec<u8>,
}

struct Document {
    text: TextFields,
    drops: Rc<Cell<usize>>,
}

impl Drop for Document {
    fn drop(&mut self) {
        self.drops.set(self.drops.get() + 1);
    }
}

#[ergonomics::forward(fields = text, borrow)]
impl Document {
    fn name(&self) -> &str;

    fn bytes<'view>(&'view self) -> &'view [u8];

    #[forward(field = name)]
    fn owned_name(&self) -> &String;
}

#[test]
fn shared_views_use_the_original_storage_and_ordinary_coercions() {
    let drops = Rc::new(Cell::new(0));
    let document = Document {
        text: TextFields {
            name: "audit".into(),
            bytes: vec![2, 3, 5],
        },
        drops: Rc::clone(&drops),
    };
    assert_eq!(document.name(), "audit");
    assert_eq!(document.bytes(), &[2, 3, 5]);
    assert!(std::ptr::eq(document.owned_name(), &document.text.name));
    assert_eq!(document.name().as_ptr(), document.text.name.as_ptr());
    assert_eq!(document.bytes().as_ptr(), document.text.bytes.as_ptr());
    assert_eq!(drops.get(), 0);
    drop(document);
    assert_eq!(drops.get(), 1);
}

struct ArrayFields {
    bytes: [u8; 3],
}

struct Constant {
    inner: ArrayFields,
}

#[ergonomics::forward(fields = inner, borrow)]
impl Constant {
    const fn bytes(&self) -> &[u8];
}

const CONSTANT: Constant = Constant {
    inner: ArrayFields { bytes: [3, 5, 8] },
};
const BORROWED: &[u8] = CONSTANT.bytes();

#[test]
fn const_borrowing_keeps_slice_metadata() {
    let getter: fn(&Constant) -> &[u8] = Constant::bytes;
    assert_eq!(BORROWED, &[3, 5, 8]);
    let value = Constant {
        inner: ArrayFields { bytes: [1, 4, 9] },
    };
    assert_eq!(getter(&value).as_ptr(), value.inner.bytes.as_ptr());
}

struct Tail<T: ?Sized> {
    value: T,
}

struct UnsizedOwner<T: ?Sized> {
    inner: Tail<T>,
}

#[ergonomics::forward(fields = inner, borrow)]
impl<T: ?Sized> UnsizedOwner<T> {
    fn value(&self) -> &T;
}

#[test]
fn unsized_owners_keep_their_metadata_and_borrowed_identity() {
    let sized = UnsizedOwner {
        inner: Tail { value: [7, 11, 13] },
    };
    let owner: &UnsizedOwner<[u8]> = &sized;
    assert_eq!(owner.value(), &[7, 11, 13]);
    assert!(std::ptr::eq(owner.value(), &sized.inner.value[..]));
}
