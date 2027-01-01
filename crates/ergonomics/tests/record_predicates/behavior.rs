use std::cell::{Cell, RefCell};
use std::rc::Rc;

type Trace = Rc<RefCell<Vec<&'static str>>>;

struct Failure {
    field: &'static str,
    identity: Rc<()>,
}

struct Callback {
    trace: Trace,
}

fn callback(value: &Callback) -> Result<(), Failure> {
    value.trace.borrow_mut().push("callback");
    Ok(())
}

#[derive(ergonomics::Validate)]
#[validate(error = Failure, check(Self::record))]
struct Limits {
    trace: Trace,
    errors: Cell<usize>,
    drops: Rc<Cell<usize>>,
    identity: Rc<()>,
    #[validate(
        predicate = |value| {
            self.trace.borrow_mut().push("first");
            *value != 0
        },
        error = self.failure("first"),
    )]
    first: u8,
    #[validate(callback)]
    middle: Callback,
    #[validate(
        predicate = |value| {
            self.trace.borrow_mut().push("last");
            *value != 0
        },
        error = self.failure("last"),
    )]
    last: u8,
}

impl Limits {
    fn new() -> Self {
        let trace = Rc::new(RefCell::new(Vec::new()));
        Self {
            trace: Rc::clone(&trace),
            errors: Cell::new(0),
            drops: Rc::new(Cell::new(0)),
            identity: Rc::new(()),
            first: 1,
            middle: Callback { trace },
            last: 1,
        }
    }

    fn failure(&self, field: &'static str) -> Failure {
        self.errors.set(self.errors.get() + 1);
        Failure {
            field,
            identity: Rc::clone(&self.identity),
        }
    }

    fn record(&self) -> Result<(), Failure> {
        self.trace.borrow_mut().push("record");
        Ok(())
    }
}

impl Drop for Limits {
    fn drop(&mut self) {
        self.drops.set(self.drops.get() + 1);
    }
}

#[test]
fn predicates_interleave_with_callbacks_before_record_checks() {
    let value = Limits::new();
    assert!(value.validate().is_ok());
    assert_eq!(
        *value.trace.borrow(),
        ["first", "callback", "last", "record"]
    );
    assert_eq!(value.errors.get(), 0);
    assert_eq!(value.drops.get(), 0);
}

#[test]
fn first_failure_is_lazy_exact_and_stops_later_checks() {
    let mut value = Limits::new();
    value.first = 0;
    let error = value.validate().unwrap_err();
    assert_eq!(error.field, "first");
    assert!(Rc::ptr_eq(&error.identity, &value.identity));
    assert_eq!(*value.trace.borrow(), ["first"]);
    assert_eq!(value.errors.get(), 1);
    assert_eq!(value.drops.get(), 0);
}

#[test]
fn later_failure_keeps_prior_effects_and_skips_record_checks() {
    let mut value = Limits::new();
    value.last = 0;
    assert_eq!(value.validate().unwrap_err().field, "last");
    assert_eq!(*value.trace.borrow(), ["first", "callback", "last"]);
    assert_eq!(value.errors.get(), 1);
}

#[test]
fn every_call_rechecks_without_moving_or_dropping_the_owner() {
    let value = Limits::new();
    let drops = Rc::clone(&value.drops);
    assert!(value.validate().is_ok());
    assert!(value.validate().is_ok());
    assert_eq!(value.trace.borrow().len(), 8);
    assert_eq!(drops.get(), 0);
    drop(value);
    assert_eq!(drops.get(), 1);
}

#[derive(ergonomics::Validate)]
#[validate(error = &'static str)]
struct Panicking {
    #[validate(
        predicate = |value| { assert!(*value != 0, "predicate panic"); true },
        error = unused_error(),
    )]
    value: u8,
}

#[test]
fn success_never_evaluates_a_panicking_error_expression() {
    assert_eq!(Panicking { value: 1 }.validate(), Ok(()));
}

#[test]
fn predicate_panics_are_not_caught_by_the_generated_method() {
    assert!(std::panic::catch_unwind(|| Panicking { value: 0 }.validate()).is_err());
}

fn unused_error() -> &'static str {
    panic!("unused error")
}
