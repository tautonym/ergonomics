use std::cell::{Cell, RefCell};
use std::rc::Rc;

type Trace = Rc<RefCell<Vec<&'static str>>>;

struct Failure {
    step: &'static str,
    identity: Rc<()>,
}

struct Probe {
    step: &'static str,
    trace: Trace,
    identity: Rc<()>,
    drops: Rc<Cell<usize>>,
    fail: bool,
    panics: bool,
}

impl Drop for Probe {
    fn drop(&mut self) {
        self.drops.set(self.drops.get() + 1);
    }
}

fn selected(value: &Probe) -> Result<(), Failure> {
    value.trace.borrow_mut().push(value.step);
    assert!(!value.panics, "callback panic");
    if value.fail {
        Err(Failure {
            step: value.step,
            identity: Rc::clone(&value.identity),
        })
    } else {
        Ok(())
    }
}

#[derive(ergonomics::Validate)]
#[validate(check(record_first, record_last), error = Failure)]
struct Record {
    #[validate(selected, self::selected)]
    first: Probe,
    unselected: String,
    #[validate(selected)]
    second: Probe,
    owner_failure: bool,
}

fn record_first(value: &Record) -> Result<(), Failure> {
    value.first.trace.borrow_mut().push("record-first");
    if value.owner_failure {
        Err(Failure {
            step: "record-first",
            identity: Rc::clone(&value.first.identity),
        })
    } else {
        Ok(())
    }
}

fn record_last(value: &Record) -> Result<(), Failure> {
    value.first.trace.borrow_mut().push("record-last");
    Ok(())
}

struct Harness {
    record: Record,
    trace: Trace,
    identity: Rc<()>,
    drops: Rc<Cell<usize>>,
}

impl Harness {
    fn new() -> Self {
        let trace = Rc::new(RefCell::new(Vec::new()));
        let identity = Rc::new(());
        let drops = Rc::new(Cell::new(0));
        let probe = |step| Probe {
            step,
            trace: Rc::clone(&trace),
            identity: Rc::clone(&identity),
            drops: Rc::clone(&drops),
            fail: false,
            panics: false,
        };
        Self {
            record: Record {
                first: probe("first"),
                unselected: String::from("retained"),
                second: probe("second"),
                owner_failure: false,
            },
            trace,
            identity,
            drops,
        }
    }
}

#[test]
fn field_lists_precede_record_lists_in_exact_order() {
    let harness = Harness::new();
    assert!(harness.record.validate().is_ok());
    assert_eq!(
        *harness.trace.borrow(),
        ["first", "first", "second", "record-first", "record-last"]
    );
    assert_eq!(harness.record.unselected, "retained");
    assert_eq!(harness.drops.get(), 0);
}

#[test]
fn the_first_field_error_is_returned_without_later_calls() {
    let mut harness = Harness::new();
    harness.record.first.fail = true;
    let error = harness.record.validate().unwrap_err();
    assert_eq!(error.step, "first");
    assert!(Rc::ptr_eq(&error.identity, &harness.identity));
    assert_eq!(*harness.trace.borrow(), ["first"]);
    assert_eq!(harness.drops.get(), 0);
    assert_eq!(harness.record.unselected, "retained");
}

#[test]
fn later_field_failure_suppresses_all_record_checks() {
    let mut harness = Harness::new();
    harness.record.second.fail = true;
    let error = harness.record.validate().unwrap_err();
    assert_eq!(error.step, "second");
    assert!(Rc::ptr_eq(&error.identity, &harness.identity));
    assert_eq!(*harness.trace.borrow(), ["first", "first", "second"]);
}

#[test]
fn record_failure_stops_the_remaining_record_list() {
    let mut harness = Harness::new();
    harness.record.owner_failure = true;
    let error = harness.record.validate().unwrap_err();
    assert_eq!(error.step, "record-first");
    assert!(Rc::ptr_eq(&error.identity, &harness.identity));
    assert_eq!(
        *harness.trace.borrow(),
        ["first", "first", "second", "record-first"]
    );
}

#[test]
fn checks_run_again_without_moving_or_dropping_fields() {
    let harness = Harness::new();
    assert!(harness.record.validate().is_ok());
    assert!(harness.record.validate().is_ok());
    assert_eq!(harness.trace.borrow().len(), 10);
    assert_eq!(harness.drops.get(), 0);
    drop(harness.record);
    assert_eq!(harness.drops.get(), 2);
}

#[test]
fn panics_propagate_and_completed_callback_effects_remain() {
    let mut harness = Harness::new();
    harness.record.second.panics = true;
    let outcome =
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| harness.record.validate()));
    assert!(outcome.is_err());
    assert_eq!(*harness.trace.borrow(), ["first", "first", "second"]);
    assert_eq!(harness.drops.get(), 0);
}
