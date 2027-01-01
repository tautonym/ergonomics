use std::cell::Cell;
use std::rc::Rc;

struct Payload {
    drops: Rc<Cell<usize>>,
    text: String,
}

impl Drop for Payload {
    fn drop(&mut self) {
        self.drops.set(self.drops.get() + 1);
    }
}

struct Parcel(Payload);

#[ergonomics::builder]
impl Parcel {
    #[builder]
    fn new<'calls, T: Into<Payload>>(value: T, calls: &'calls Cell<usize>) -> Self {
        calls.set(calls.get() + 1);
        Self(value.into())
    }
}

fn payload(drops: &Rc<Cell<usize>>) -> Payload {
    Payload {
        drops: Rc::clone(drops),
        text: String::from("move only"),
    }
}

#[test]
fn building_moves_the_exact_value_and_calls_the_constructor_once() {
    let drops = Rc::new(Cell::new(0));
    let calls = Cell::new(0);
    let value = payload(&drops);
    let allocation = value.text.as_ptr();
    let pending = Parcel::builder().calls(&calls).value(value);
    assert_eq!(calls.get(), 0);
    assert_eq!(drops.get(), 0);
    let parcel = pending.build();
    assert_eq!(parcel.0.text.as_ptr(), allocation);
    assert_eq!(calls.get(), 1);
    assert_eq!(drops.get(), 0);
    drop(parcel);
    assert_eq!(drops.get(), 1);
}

#[test]
fn dropping_an_unfinished_generic_builder_drops_inputs_without_construction() {
    let drops = Rc::new(Cell::new(0));
    let calls = Cell::new(0);
    let pending = Parcel::builder().calls(&calls).value(payload(&drops));
    drop(pending);
    assert_eq!(calls.get(), 0);
    assert_eq!(drops.get(), 1);
}

struct Rejected<T>(T);
struct Checked;

#[ergonomics::builder]
impl Checked {
    #[builder]
    fn new<T>(input: T) -> Result<Self, Rejected<T>> {
        Err(Rejected(input))
    }
}

#[test]
fn an_authored_error_returns_the_same_move_only_generic_input() {
    let drops = Rc::new(Cell::new(0));
    let input = payload(&drops);
    let allocation = input.text.as_ptr();
    let Err(rejected) = Checked::builder().input(input).build() else {
        panic!("the selected constructor always rejects");
    };
    assert_eq!(rejected.0.text.as_ptr(), allocation);
    assert_eq!(drops.get(), 0);
    drop(rejected);
    assert_eq!(drops.get(), 1);
}

struct Panicking;

#[ergonomics::builder]
impl Panicking {
    #[builder]
    fn new<T>(input: T) -> Self {
        drop(input);
        panic!("authored constructor panic");
    }
}

#[test]
fn constructor_panics_propagate_with_normal_generic_input_drop() {
    let drops = Rc::new(Cell::new(0));
    let pending = Panicking::builder().input(payload(&drops));
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| pending.build()));
    assert!(result.is_err());
    assert_eq!(drops.get(), 1);
}
