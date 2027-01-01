use std::cell::RefCell;
use std::hash::{Hash, Hasher};
use std::rc::Rc;

#[derive(Default)]
struct RecordingHasher {
    writes: Vec<Vec<u8>>,
}

impl Hasher for RecordingHasher {
    fn finish(&self) -> u64 {
        panic!("a derived Hash implementation must not finish its caller's hasher")
    }

    fn write(&mut self, bytes: &[u8]) {
        self.writes.push(bytes.to_vec());
    }
}

fn hash_writes<T: Hash + ?Sized>(value: &T) -> Vec<Vec<u8>> {
    let mut state = RecordingHasher::default();
    Hash::hash(value, &mut state);
    state.writes
}

type Log = Rc<RefCell<Vec<(&'static str, &'static str)>>>;

struct Probe {
    name: &'static str,
    value: u8,
    log: Log,
    panic_on_eq: bool,
    panic_on_hash: bool,
}

impl Probe {
    fn new(name: &'static str, value: u8, log: &Log) -> Self {
        Self {
            name,
            value,
            log: Rc::clone(log),
            panic_on_eq: false,
            panic_on_hash: false,
        }
    }
}

impl PartialEq for Probe {
    fn eq(&self, other: &Self) -> bool {
        self.log.borrow_mut().push(("eq", self.name));
        assert!(!self.panic_on_eq, "selected field comparison failed");
        self.value == other.value
    }

    // This lawful override lets the test distinguish field ne forwarding
    // from the generated owner's standard default ne, which negates eq.
    #[allow(clippy::partialeq_ne_impl)]
    fn ne(&self, other: &Self) -> bool {
        self.log.borrow_mut().push(("ne", self.name));
        self.value != other.value
    }
}

impl Eq for Probe {}

impl Hash for Probe {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.log.borrow_mut().push(("hash", self.name));
        state.write_u8(self.value);
        assert!(!self.panic_on_hash, "selected field hashing failed");
    }
}

#[derive(ergonomics::PartialEq, ergonomics::Eq, ergonomics::Hash)]
struct Named {
    first: Probe,
    second: Probe,
    third: Probe,
}

fn named(values: [u8; 3], log: &Log) -> Named {
    Named {
        first: Probe::new("first", values[0], log),
        second: Probe::new("second", values[1], log),
        third: Probe::new("third", values[2], log),
    }
}

#[path = "equality/field_order.rs"]
mod field_order;
#[path = "equality/hygiene_and_visibility.rs"]
mod hygiene_and_visibility;
#[path = "equality/keys_and_generics.rs"]
mod keys_and_generics;
#[path = "equality/shapes_and_traits.rs"]
mod shapes_and_traits;
#[path = "equality/variants.rs"]
mod variants;
