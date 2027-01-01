use super::support::{Events, Failure, Input, Owner, Resource};
use std::cell::{Cell, RefCell};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::rc::Rc;

fn trace() -> (Events, Rc<Cell<&'static str>>, Rc<Cell<bool>>) {
    (
        Rc::new(RefCell::new(Vec::new())),
        Rc::new(Cell::new("not dropped")),
        Rc::new(Cell::new(false)),
    )
}

#[test]
fn conversion_owner_validation_and_assignment_run_once_in_order() {
    let (events, observed, converted) = trace();
    let owner = Owner::new(&events, &observed, &converted);
    let owner = owner
        .with_resource(Input {
            candidate: Resource::new("new", &events),
            converted,
            panic: false,
        })
        .unwrap();
    assert_eq!(*events.borrow(), ["convert", "validate", "old"]);
    assert_eq!(owner.resource.name, "new");
    assert_eq!(observed.get(), "not dropped");
    drop(owner);
    assert_eq!(
        *events.borrow(),
        ["convert", "validate", "old", "owner", "new", "retained"]
    );
    assert_eq!(observed.get(), "new");
}

#[test]
fn rejection_drops_owner_and_candidate_once_without_installing_the_candidate() {
    let (events, observed, converted) = trace();
    let owner = Owner::new(&events, &observed, &converted);
    let mut candidate = Resource::new("rejected", &events);
    candidate.reject = true;
    assert!(matches!(
        owner.with_resource(Input {
            candidate,
            converted,
            panic: false
        }),
        Err(Failure(7))
    ));
    let recorded = events.borrow();
    assert_eq!(&recorded[..2], ["convert", "validate"]);
    for label in ["rejected", "old", "retained", "owner"] {
        assert_eq!(recorded.iter().filter(|event| **event == label).count(), 1);
    }
    assert_eq!(observed.get(), "old");
}

#[test]
fn conversion_panic_drops_the_original_owner_without_running_validation() {
    let (events, observed, converted) = trace();
    let owner = Owner::new(&events, &observed, &converted);
    let candidate = Resource::new("candidate", &events);
    let result = catch_unwind(AssertUnwindSafe(|| {
        owner.with_resource(Input {
            candidate,
            converted,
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
fn validator_panic_unwinds_without_assigning() {
    let (events, observed, converted) = trace();
    let owner = Owner::new(&events, &observed, &converted);
    let mut candidate = Resource::new("candidate", &events);
    candidate.panic = true;
    let result = catch_unwind(AssertUnwindSafe(|| {
        owner.with_resource(Input {
            candidate,
            converted,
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
fn owner_and_candidate_interior_effects_remain_on_rejection() {
    #[derive(ergonomics::With)]
    struct Shared {
        #[with(validate_with_owner = Self::reject, error = Failure)]
        value: Rc<Cell<u8>>,
        observed: Rc<Cell<u8>>,
    }
    impl Shared {
        fn reject(&self, candidate: &Rc<Cell<u8>>) -> Result<(), Failure> {
            self.observed.set(self.value.get());
            candidate.set(candidate.get() + 1);
            Err(Failure(3))
        }
    }
    let observed = Rc::new(Cell::new(0));
    let candidate = Rc::new(Cell::new(7));
    let owner = Shared {
        value: Rc::new(Cell::new(9)),
        observed: observed.clone(),
    };
    assert!(matches!(
        owner.with_value(candidate.clone()),
        Err(Failure(3))
    ));
    assert_eq!(observed.get(), 9);
    assert_eq!(candidate.get(), 8);
}
