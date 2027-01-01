use super::payload;
use std::cell::Cell;
use std::rc::Rc;

struct CheckedOwned<T> {
    accepted: T,
}

struct Returned<T> {
    input: T,
    code: u8,
}

#[ergonomics::builder]
impl<T> CheckedOwned<T> {
    #[builder]
    fn new(input: T, #[builder(default = true)] accept: bool) -> Result<Self, Returned<T>> {
        if accept {
            Ok(Self { accepted: input })
        } else {
            Err(Returned { input, code: 17 })
        }
    }
}

#[test]
fn success_receives_the_original_owned_allocation() {
    let drops = Rc::new(Cell::new(0));
    let input = payload(&drops);
    let allocation = input.bytes.as_ptr();
    let value = CheckedOwned::builder()
        .input(input)
        .build()
        .ok()
        .expect("accepted");
    assert_eq!(value.accepted.bytes.as_ptr(), allocation);
    assert_eq!(drops.get(), 0);
    drop(value);
    assert_eq!(drops.get(), 1);
}

#[test]
fn errors_can_return_the_rejected_nonclone_input_without_extra_bounds() {
    let drops = Rc::new(Cell::new(0));
    let input = payload(&drops);
    let allocation = input.bytes.as_ptr();
    let failure = CheckedOwned::builder()
        .input(input)
        .accept(false)
        .build()
        .err()
        .expect("rejected");
    assert_eq!(failure.input.bytes.as_ptr(), allocation);
    assert_eq!(failure.code, 17);
    assert_eq!(drops.get(), 0);
    drop(failure);
    assert_eq!(drops.get(), 1);
}
