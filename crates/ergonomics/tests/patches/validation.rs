use std::cell::Cell;
use std::rc::Rc;

#[derive(Debug, PartialEq)]
struct RangeError {
    lower: u8,
    upper: u8,
}

#[derive(ergonomics::Patch)]
#[patch(validate = Self::validate, error = RangeError)]
struct Range {
    #[patch]
    lower: u8,
    #[patch]
    upper: u8,
    calls: Rc<Cell<usize>>,
    retained: String,
}

impl Range {
    fn validate(&self) -> Result<(), RangeError> {
        self.calls.set(self.calls.get() + 1);
        if self.lower <= self.upper {
            Ok(())
        } else {
            Err(RangeError {
                lower: self.lower,
                upper: self.upper,
            })
        }
    }
}

fn original(calls: &Rc<Cell<usize>>) -> Range {
    Range {
        lower: 1,
        upper: 4,
        calls: Rc::clone(calls),
        retained: "unchanged".into(),
    }
}

#[test]
fn cross_field_validation_observes_the_complete_candidate_once() {
    let calls = Rc::new(Cell::new(0));
    let value = RangePatch::new()
        .lower(8)
        .upper(9)
        .try_apply(original(&calls))
        .expect("combined update is valid");
    assert_eq!((value.lower, value.upper), (8, 9));
    assert_eq!(value.retained, "unchanged");
    assert_eq!(calls.get(), 1);
}

#[test]
fn failure_recovers_original_state_and_the_request_for_retry() {
    let calls = Rc::new(Cell::new(0));
    let original = original(&calls);
    let address = original.retained.as_ptr();
    let rejected = RangePatch::new()
        .lower(7)
        .try_apply(original)
        .err()
        .expect("lower would exceed upper");
    assert_eq!(rejected.error(), &RangeError { lower: 7, upper: 4 });
    assert_eq!(
        (rejected.original().lower, rejected.original().upper),
        (1, 4)
    );
    assert_eq!(rejected.original().retained.as_ptr(), address);
    assert!(!rejected.patch().is_empty());
    assert_eq!(calls.get(), 1);

    let (original, patch, error) = rejected.into_parts();
    assert_eq!(error, RangeError { lower: 7, upper: 4 });
    let updated = patch
        .upper(9)
        .try_apply(original)
        .expect("repair the patch");
    assert_eq!((updated.lower, updated.upper), (7, 9));
    assert_eq!(updated.retained.as_ptr(), address);
    assert_eq!(calls.get(), 2);
}

#[test]
fn an_empty_checked_patch_still_validates_the_supplied_owner() {
    let calls = Rc::new(Cell::new(0));
    let mut invalid = original(&calls);
    invalid.lower = 6;
    let rejected = RangePatch::new()
        .try_apply(invalid)
        .err()
        .expect("empty does not bypass validation");
    assert!(rejected.patch().is_empty());
    assert_eq!(
        (rejected.original().lower, rejected.original().upper),
        (6, 4)
    );
    assert_eq!(calls.get(), 1);
}

#[test]
fn validator_observations_are_not_rolled_back_with_field_bindings() {
    let calls = Rc::new(Cell::new(0));
    let rejected = RangePatch::new()
        .upper(0)
        .try_apply(original(&calls))
        .err()
        .expect("the selected binding is rejected");
    assert_eq!(rejected.original().upper, 4);
    // The borrowed validator can still perform explicit interior/external effects.
    assert_eq!(rejected.original().calls.get(), 1);
    assert_eq!(calls.get(), 1);
}
