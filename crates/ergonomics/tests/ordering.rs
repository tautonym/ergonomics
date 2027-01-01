use std::cell::RefCell;
use std::cmp::Ordering;
use std::rc::Rc;

fn require_ordered<T: Ord + ?Sized>() {}

type Log = Rc<RefCell<Vec<(&'static str, &'static str)>>>;

struct Probe {
    name: &'static str,
    value: i32,
    log: Log,
    panic_on_compare: bool,
}

impl Probe {
    fn new(name: &'static str, value: i32, log: &Log) -> Self {
        Self {
            name,
            value,
            log: Rc::clone(log),
            panic_on_compare: false,
        }
    }
}

impl PartialEq for Probe {
    fn eq(&self, other: &Self) -> bool {
        self.log.borrow_mut().push(("eq", self.name));
        self.value == other.value
    }
}

impl Eq for Probe {}

// Both methods implement the same order. Distinct instrumentation verifies
// which trait operation the generated owner forwards to each field.
#[allow(clippy::non_canonical_partial_ord_impl)]
impl PartialOrd for Probe {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.log.borrow_mut().push(("partial_cmp", self.name));
        assert!(!self.panic_on_compare, "selected field comparison failed");
        Some(self.value.cmp(&other.value))
    }
}

impl Ord for Probe {
    fn cmp(&self, other: &Self) -> Ordering {
        self.log.borrow_mut().push(("cmp", self.name));
        assert!(!self.panic_on_compare, "selected field comparison failed");
        self.value.cmp(&other.value)
    }
}

#[derive(ergonomics::PartialEq, ergonomics::Eq, ergonomics::PartialOrd, ergonomics::Ord)]
struct Named {
    first: Probe,
    second: Probe,
    third: Probe,
}

fn named(values: [i32; 3], log: &Log) -> Named {
    Named {
        first: Probe::new("first", values[0], log),
        second: Probe::new("second", values[1], log),
        third: Probe::new("third", values[2], log),
    }
}

#[path = "ordering/discriminants.rs"]
mod discriminants;
#[path = "ordering/field_order.rs"]
mod field_order;
#[path = "ordering/keys_and_generics.rs"]
mod keys_and_generics;
#[path = "ordering/shapes_and_bounds.rs"]
mod shapes_and_bounds;
#[path = "ordering/traits_and_hygiene.rs"]
mod traits_and_hygiene;
#[path = "ordering/variants.rs"]
mod variants;
