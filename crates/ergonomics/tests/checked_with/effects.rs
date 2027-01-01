use super::support::{Events, Failure, Input, Owner, Resource};
use std::cell::{Cell, RefCell};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::rc::Rc;

fn trace() -> (Events, Rc<Cell<&'static str>>) {
    (
        Rc::new(RefCell::new(Vec::new())),
        Rc::new(Cell::new("not dropped")),
    )
}

#[test]
fn conversion_validation_and_assignment_run_once_in_order() {
    let (events, observed) = trace();
    let owner = Owner::new(&events, &observed);
    let candidate = Resource::new("new", &events);
    let owner = owner
        .with_resource(Input {
            candidate,
            panic: false,
        })
        .unwrap();
    assert_eq!(*events.borrow(), ["convert", "validate", "old"]);
    assert_eq!(owner.resource.name, "new");
    assert_eq!(owner.retained.name, "retained");
    assert_eq!(observed.get(), "not dropped");
    drop(owner);
    assert_eq!(
        *events.borrow(),
        ["convert", "validate", "old", "owner", "new", "retained"]
    );
    assert_eq!(observed.get(), "new");
}

#[test]
fn rejection_drops_both_inputs_once_without_installing_the_candidate() {
    let (events, observed) = trace();
    let owner = Owner::new(&events, &observed);
    let mut candidate = Resource::new("rejected", &events);
    candidate.reject = true;
    let result = owner.with_resource(Input {
        candidate,
        panic: false,
    });
    assert!(matches!(result, Err(Failure(7))));
    let recorded = events.borrow();
    assert_eq!(&recorded[..2], ["convert", "validate"]);
    for label in ["rejected", "old", "retained", "owner"] {
        assert_eq!(recorded.iter().filter(|event| **event == label).count(), 1);
    }
    assert_eq!(observed.get(), "old");
}

#[test]
fn conversion_panic_never_runs_validation_or_assigns() {
    let (events, observed) = trace();
    let owner = Owner::new(&events, &observed);
    let candidate = Resource::new("candidate", &events);
    let result = catch_unwind(AssertUnwindSafe(|| {
        owner.with_resource(Input {
            candidate,
            panic: true,
        })
    }));
    assert!(result.is_err());
    let recorded = events.borrow();
    assert_eq!(recorded[0], "convert");
    assert!(!recorded.contains(&"validate"));
    for label in ["candidate", "old", "retained", "owner"] {
        assert_eq!(recorded.iter().filter(|event| **event == label).count(), 1);
    }
    assert_eq!(observed.get(), "old");
}

#[test]
fn validator_panic_unwinds_normally_without_assigning() {
    let (events, observed) = trace();
    let owner = Owner::new(&events, &observed);
    let mut candidate = Resource::new("candidate", &events);
    candidate.panic = true;
    let result = catch_unwind(AssertUnwindSafe(|| {
        owner.with_resource(Input {
            candidate,
            panic: false,
        })
    }));
    assert!(result.is_err());
    let recorded = events.borrow();
    assert_eq!(&recorded[..2], ["convert", "validate"]);
    for label in ["candidate", "old", "retained", "owner"] {
        assert_eq!(recorded.iter().filter(|event| **event == label).count(), 1);
    }
    assert_eq!(observed.get(), "old");
}

#[test]
fn shared_validator_effects_are_retained_even_when_rejected() {
    fn reject(value: &Rc<Cell<u8>>) -> Result<(), Failure> {
        value.set(value.get() + 1);
        Err(Failure(3))
    }
    #[derive(ergonomics::With)]
    struct Shared {
        #[with(validate = reject, error = Failure)]
        count: Rc<Cell<u8>>,
    }
    let observed = Rc::new(Cell::new(0));
    let result = Shared {
        count: Rc::new(Cell::new(9)),
    }
    .with_count(observed.clone());
    assert!(matches!(result, Err(Failure(3))));
    assert_eq!(observed.get(), 1);
}
