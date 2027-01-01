use std::cell::Cell;
use std::rc::Rc;

struct Payload {
    bytes: Box<[u8]>,
    drops: Rc<Cell<usize>>,
}

impl Drop for Payload {
    fn drop(&mut self) {
        self.drops.set(self.drops.get() + 1);
    }
}

struct Rejected(Payload);
struct DropProbe(Rc<Cell<usize>>);

impl Drop for DropProbe {
    fn drop(&mut self) {
        self.0.set(self.0.get() + 1);
    }
}

struct Backend {
    calls: Rc<Cell<usize>>,
    reject: bool,
}

impl Backend {
    fn take(self, input: Payload) -> Result<Payload, Rejected> {
        self.calls.set(self.calls.get() + 1);
        if self.reject {
            Err(Rejected(input))
        } else {
            Ok(input)
        }
    }
}

trait Transfer {
    type Item;
    type Error;
    fn take(self, input: Self::Item) -> Result<Self::Item, Self::Error>;
}

struct Handle {
    inner: Backend,
    _remaining: DropProbe,
}

#[ergonomics::delegate(to = inner)]
impl Transfer for Handle {
    type Item = Payload;
    type Error = Rejected;
    fn take(self, mut input: Self::Item) -> Result<Self::Item, Self::Error>;
}

#[test]
fn consuming_results_preserve_identity_and_drop_other_fields_once() {
    let calls = Rc::new(Cell::new(0));
    let owner_drops = Rc::new(Cell::new(0));
    let payload_drops = Rc::new(Cell::new(0));
    let input = Payload {
        bytes: Box::from([1, 2, 3]),
        drops: payload_drops.clone(),
    };
    let address = input.bytes.as_ptr();
    let handle = Handle {
        inner: Backend {
            calls: calls.clone(),
            reject: false,
        },
        _remaining: DropProbe(owner_drops.clone()),
    };
    let Ok(output) = handle.take(input) else {
        panic!("expected successful transfer")
    };
    assert_eq!(output.bytes.as_ptr(), address);
    assert_eq!(
        (calls.get(), owner_drops.get(), payload_drops.get()),
        (1, 1, 0)
    );
    drop(output);
    assert_eq!(payload_drops.get(), 1);
}

#[test]
fn associated_errors_return_exact_move_only_values() {
    let calls = Rc::new(Cell::new(0));
    let owner_drops = Rc::new(Cell::new(0));
    let payload_drops = Rc::new(Cell::new(0));
    let input = Payload {
        bytes: Box::from([9]),
        drops: payload_drops.clone(),
    };
    let address = input.bytes.as_ptr();
    let handle = Handle {
        inner: Backend {
            calls: calls.clone(),
            reject: true,
        },
        _remaining: DropProbe(owner_drops.clone()),
    };
    let Err(Rejected(input)) = handle.take(input) else {
        panic!("expected the authored error")
    };
    assert_eq!(input.bytes.as_ptr(), address);
    assert_eq!(
        (calls.get(), owner_drops.get(), payload_drops.get()),
        (1, 1, 0)
    );
    drop(input);
    assert_eq!(payload_drops.get(), 1);
}

struct Reader(u8);
impl Reader {
    fn read(&self) -> u8 {
        self.0
    }
    fn add(&mut self, amount: u8) -> u8 {
        self.0 += amount;
        self.0
    }
}

trait Finish {
    fn read(self) -> u8;
    fn add(self, amount: u8) -> u8;
}

struct DropOwner {
    inner: Reader,
    dropped: Rc<Cell<usize>>,
}

impl Drop for DropOwner {
    fn drop(&mut self) {
        self.dropped.set(self.dropped.get() + 1);
    }
}

#[ergonomics::delegate(to = inner)]
impl Finish for DropOwner {
    fn read(self) -> u8;
    fn add(mut self, amount: u8) -> u8;
}

#[test]
fn consuming_wrapper_can_borrow_a_target_and_keep_its_drop_implementation() {
    let dropped = Rc::new(Cell::new(0));
    let owner = DropOwner {
        inner: Reader(11),
        dropped: dropped.clone(),
    };
    assert_eq!(owner.read(), 11);
    assert_eq!(dropped.get(), 1);
}

#[test]
fn mutable_owned_receiver_permits_a_mutable_target_borrow() {
    let dropped = Rc::new(Cell::new(0));
    let owner = DropOwner {
        inner: Reader(11),
        dropped: dropped.clone(),
    };
    assert_eq!(owner.add(7), 18);
    assert_eq!(dropped.get(), 1);
}
