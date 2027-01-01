use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

fn cloned<T: Clone>(value: &T) -> T {
    T::clone(value)
}

fn copied<T: Copy>(value: T) -> (T, T) {
    (value, value)
}

fn assert_clone_and_copy<T: Clone + Copy>() {}

struct NoClone {
    text: String,
}

trait Schema {
    type Value;
}

struct SharedSchema;

impl Schema for SharedSchema {
    type Value = Arc<NoClone>;
}

struct NumberSchema;

impl Schema for NumberSchema {
    type Value = u64;
}

type Log = Rc<RefCell<Vec<(&'static str, &'static str)>>>;

struct Trace {
    name: &'static str,
    log: Log,
    panic_on_clone: bool,
}

impl Trace {
    fn new(name: &'static str, log: &Log) -> Self {
        Self {
            name,
            log: Rc::clone(log),
            panic_on_clone: false,
        }
    }
}

impl Clone for Trace {
    fn clone(&self) -> Self {
        self.log.borrow_mut().push(("clone", self.name));
        assert!(!self.panic_on_clone, "selected clone failed");
        Self {
            name: self.name,
            log: Rc::clone(&self.log),
            panic_on_clone: false,
        }
    }

    fn clone_from(&mut self, source: &Self) {
        self.log.borrow_mut().push(("clone_from", source.name));
        self.name = source.name;
    }
}

impl Drop for Trace {
    fn drop(&mut self) {
        self.log.borrow_mut().push(("drop", self.name));
    }
}

#[derive(ergonomics::Clone)]
struct NamedTrace {
    first: Trace,
    second: Trace,
    third: Trace,
}

#[path = "ownership/bounds.rs"]
mod bounds;
#[path = "ownership/clone_and_drop.rs"]
mod clone_and_drop;
#[path = "ownership/clone_order.rs"]
mod clone_order;
#[path = "ownership/construction.rs"]
mod construction;
#[path = "ownership/handles_and_generics.rs"]
mod handles_and_generics;
#[path = "ownership/hygiene_and_visibility.rs"]
mod hygiene_and_visibility;
