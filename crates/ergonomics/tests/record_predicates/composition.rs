#[derive(Debug, PartialEq, Eq)]
enum Failure {
    Lower,
    Upper,
    Order,
}

#[derive(
    Debug,
    ergonomics::Builder,
    ergonomics::Default,
    ergonomics::With,
    ergonomics::Validate,
    ergonomics::Patch,
)]
#[default(builder)]
#[validate(error = Failure, check(Self::ordered))]
#[patch(validate = Self::validate, error = Failure)]
struct Limits {
    #[builder(default = 0)]
    #[with]
    #[patch]
    #[validate(predicate = |value| *value > 0, error = Failure::Lower)]
    lower: usize,
    #[builder(default = 0)]
    #[with]
    #[patch]
    #[validate(predicate = |value| *value > 0, error = Failure::Upper)]
    upper: usize,
}

impl Limits {
    fn ordered(&self) -> Result<(), Failure> {
        if self.lower <= self.upper {
            Ok(())
        } else {
            Err(Failure::Order)
        }
    }
}

#[test]
fn construction_and_unchecked_setters_keep_explicit_acceptance() {
    assert_eq!(Limits::default().validate(), Err(Failure::Lower));
    assert_eq!(Limits::builder().build().validate(), Err(Failure::Lower));
    let value = Limits::builder().lower(1).upper(3).build();
    assert_eq!(value.validate(), Ok(()));
    let value = value.with_lower(0).with_upper(7);
    assert_eq!(value.validate(), Err(Failure::Lower));
}

#[test]
fn checked_patch_validates_the_combined_candidate_and_preserves_recovery() {
    let original = Limits::builder().lower(1).upper(3).build();
    let rejected = LimitsPatch::new().lower(5).try_apply(original).unwrap_err();
    assert_eq!(rejected.error(), &Failure::Order);
    let (original, patch, _) = rejected.into_parts();
    assert_eq!((original.lower, original.upper), (1, 3));
    let accepted = patch.upper(8).try_apply(original).unwrap();
    assert_eq!((accepted.lower, accepted.upper), (5, 8));
}
