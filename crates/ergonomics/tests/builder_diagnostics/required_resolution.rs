use super::Token;
use std::cell::RefCell;

trait Family {
    type Item;
}

struct Messages;

impl Family for Messages {
    type Item = Token;
}

#[derive(ergonomics::Builder)]
struct Packet<'a, F: Family, const N: usize> {
    payload: F::Item,
    bytes: &'a [u8; N],
    #[builder(default)]
    fallback: F::Item,
    #[builder(required)]
    previous: Option<F::Item>,
}

#[test]
fn required_slots_compose_with_associated_types_const_borrows_and_supplied_defaults() {
    let payload = vec![1, 2, 3];
    let allocation = payload.as_ptr();
    let bytes = [4, 5, 6];
    let packet = Packet::<Messages, 3>::builder()
        .previous(None)
        .fallback(Token(vec![7]))
        .bytes(&bytes)
        .payload(Token(payload))
        .build();

    assert_eq!(packet.payload.0, [1, 2, 3]);
    assert_eq!(packet.payload.0.as_ptr(), allocation);
    assert!(std::ptr::eq(packet.bytes, &bytes));
    assert_eq!(packet.fallback.0, [7]);
    assert!(packet.previous.is_none());
}

thread_local! {
    static CONSTRUCTOR_EVENTS: RefCell<Vec<&'static str>> = const { RefCell::new(Vec::new()) };
}

fn default_limit() -> usize {
    CONSTRUCTOR_EVENTS.with(|events| events.borrow_mut().push("default"));
    2
}

struct Checked<T>(T);

#[ergonomics::builder]
impl<T: AsRef<[u8]>> Checked<T> {
    #[builder]
    fn new(value: T, #[builder(default = default_limit())] limit: usize) -> Result<Self, T> {
        CONSTRUCTOR_EVENTS.with(|events| events.borrow_mut().push("constructor"));
        if value.as_ref().len() > limit {
            Err(value)
        } else {
            Ok(Self(value))
        }
    }
}

#[test]
fn required_resolution_retains_constructor_validation_and_owned_rejection() {
    CONSTRUCTOR_EVENTS.with(|events| events.borrow_mut().clear());
    let bytes = vec![1, 2, 3];
    let allocation = bytes.as_ptr();
    let pending = Checked::builder().value(Token(bytes));
    CONSTRUCTOR_EVENTS.with(|events| assert!(events.borrow().is_empty()));
    let rejected = match pending.build() {
        Ok(_) => panic!("the omitted limit must be validated"),
        Err(value) => value,
    };
    assert_eq!(rejected.0.as_ptr(), allocation);
    CONSTRUCTOR_EVENTS.with(|events| {
        assert_eq!(*events.borrow(), ["default", "constructor"]);
        events.borrow_mut().clear();
    });

    let accepted = match Checked::builder().limit(3).value(rejected).build() {
        Ok(value) => value,
        Err(_) => panic!("the supplied limit accepts the recovered value"),
    };
    let accepted = accepted.0;
    assert_eq!(accepted.0.as_ptr(), allocation);
    CONSTRUCTOR_EVENTS.with(|events| assert_eq!(*events.borrow(), ["constructor"]));
}
