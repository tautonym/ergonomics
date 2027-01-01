use std::cell::Cell;
use std::rc::Rc;

struct Token {
    text: String,
    drops: Rc<Cell<usize>>,
}

impl Drop for Token {
    fn drop(&mut self) {
        self.drops.set(self.drops.get() + 1);
    }
}

fn token(drops: &Rc<Cell<usize>>) -> Token {
    Token {
        text: String::from("original allocation"),
        drops: Rc::clone(drops),
    }
}

type Reply<T> = core::result::Result<T, Token>;
struct Parcel(Token);

#[ergonomics::builder]
impl Parcel {
    #[builder]
    fn new<'calls>(value: Token, accepted: bool, calls: &'calls Cell<usize>) -> Reply<Self> {
        calls.set(calls.get() + 1);
        if accepted {
            Ok(Self(value))
        } else {
            Err(value)
        }
    }
}

#[test]
fn successful_building_moves_once_without_clone_or_debug_bounds() {
    let drops = Rc::new(Cell::new(0));
    let calls = Cell::new(0);
    let input = token(&drops);
    let address = input.text.as_ptr();
    let pending = Parcel::builder().value(input).accepted(true).calls(&calls);
    assert_eq!(calls.get(), 0);
    let Ok(parcel) = pending.build() else {
        panic!("accepted input must succeed");
    };
    assert_eq!(parcel.0.text.as_ptr(), address);
    assert_eq!(calls.get(), 1);
    assert_eq!(drops.get(), 0);
    drop(parcel);
    assert_eq!(drops.get(), 1);
}

#[test]
fn errors_return_the_exact_owned_input_without_early_drop() {
    let drops = Rc::new(Cell::new(0));
    let calls = Cell::new(0);
    let input = token(&drops);
    let address = input.text.as_ptr();
    let Err(error) = Parcel::builder()
        .value(input)
        .accepted(false)
        .calls(&calls)
        .build()
    else {
        panic!("rejected input must fail");
    };
    assert_eq!(error.text.as_ptr(), address);
    assert_eq!(calls.get(), 1);
    assert_eq!(drops.get(), 0);
    drop(error);
    assert_eq!(drops.get(), 1);
}

#[test]
fn dropping_an_unfinished_alias_builder_does_not_construct() {
    let drops = Rc::new(Cell::new(0));
    let calls = Cell::new(0);
    let pending = Parcel::builder().value(token(&drops)).calls(&calls);
    drop(pending);
    assert_eq!(calls.get(), 0);
    assert_eq!(drops.get(), 1);
}

struct Panicking;

#[ergonomics::builder]
impl Panicking {
    #[builder]
    fn new(value: Token) -> Reply<Self> {
        drop(value);
        panic!("authored failure");
    }
}

#[test]
fn authored_panics_unwind_once_through_the_generated_type_proof() {
    let drops = Rc::new(Cell::new(0));
    let pending = Panicking::builder().value(token(&drops));
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| pending.build()));
    assert!(result.is_err());
    assert_eq!(drops.get(), 1);
}

type LocalError<T> = core::result::Result<T, Rc<u8>>;
struct ThreadReady(u8);

#[ergonomics::builder]
impl ThreadReady {
    #[builder]
    fn new(value: u8) -> LocalError<Self> {
        Ok(Self(value))
    }
}

fn assert_send_sync<T: Send + Sync>(_: &T) {}

#[test]
fn an_output_only_non_send_error_does_not_restrict_builder_auto_traits() {
    let pending = ThreadReady::builder().value(8);
    assert_send_sync(&pending);
    assert_eq!(pending.build().unwrap().0, 8);
}

type Checked<T, E> = core::result::Result<T, E>;
struct GenericRejected;

#[ergonomics::builder]
impl GenericRejected {
    #[builder]
    fn new<T>(value: T) -> Checked<Self, T> {
        Err(value)
    }
}

#[test]
fn a_generic_alias_error_is_returned_without_new_trait_bounds() {
    let drops = Rc::new(Cell::new(0));
    let input = token(&drops);
    let address = input.text.as_ptr();
    let Err(error) = GenericRejected::builder().value(input).build() else {
        panic!("constructor always returns its input");
    };
    assert_eq!(error.text.as_ptr(), address);
    assert_eq!(drops.get(), 0);
    drop(error);
    assert_eq!(drops.get(), 1);
}
