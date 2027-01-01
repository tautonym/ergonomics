use core::cell::Cell;

#[derive(ergonomics::Default, ergonomics::Builder, ergonomics::With, ergonomics::Validate)]
#[validate(error = (), check(check_construction))]
struct Construction {
    #[with]
    value: u8,
    #[builder(default)]
    visits: Cell<usize>,
}

fn check_construction(value: &Construction) -> Result<(), ()> {
    value.visits.set(value.visits.get() + 1);
    if value.value == 0 {
        Err(())
    } else {
        Ok(())
    }
}

#[test]
fn default_builder_and_with_do_not_invoke_validation() {
    let defaulted = Construction::default();
    assert_eq!(defaulted.visits.get(), 0);
    assert!(defaulted.validate().is_err());
    assert_eq!(defaulted.visits.get(), 1);

    let built = Construction::builder().value(0).build();
    assert_eq!(built.visits.get(), 0);
    let replaced = built.with_value(2);
    assert_eq!(replaced.visits.get(), 0);
    assert!(replaced.validate().is_ok());
    assert_eq!(replaced.visits.get(), 1);
}

#[derive(Debug, PartialEq, Eq)]
enum LimitError {
    Zero,
    ExceedsBuffer,
}

fn positive(value: &u16) -> Result<(), LimitError> {
    if *value == 0 {
        Err(LimitError::Zero)
    } else {
        Ok(())
    }
}

#[derive(ergonomics::Validate, ergonomics::Patch)]
#[validate(error = LimitError, check(consistent))]
#[patch(validate = Self::validate, error = LimitError)]
struct Limits {
    #[validate(positive)]
    #[patch]
    batch: u16,
    #[validate(positive)]
    #[patch]
    buffer: u16,
}

fn consistent(value: &Limits) -> Result<(), LimitError> {
    if value.batch > value.buffer {
        Err(LimitError::ExceedsBuffer)
    } else {
        Ok(())
    }
}

#[ergonomics::builder]
impl Limits {
    #[builder]
    fn new(batch: u16, #[builder(default = 8)] buffer: u16) -> Result<Self, LimitError> {
        let candidate = Self { batch, buffer };
        candidate.validate()?;
        Ok(candidate)
    }
}

#[test]
fn an_authored_constructor_selects_when_validation_runs() {
    let valid = Limits::builder().batch(2).build().unwrap();
    assert_eq!((valid.batch, valid.buffer), (2, 8));
    assert_eq!(
        Limits::builder().batch(0).build().err(),
        Some(LimitError::Zero)
    );
    assert_eq!(Limits::new(9, 8).err(), Some(LimitError::ExceedsBuffer));
}

#[test]
fn checked_patch_reuses_validation_and_retains_its_recovery_contract() {
    let original = Limits::new(2, 4).unwrap();
    let rejected = LimitsPatch::new()
        .batch(9)
        .try_apply(original)
        .err()
        .unwrap();
    assert_eq!(rejected.error(), &LimitError::ExceedsBuffer);
    let (original, pending, cause) = rejected.into_parts();
    assert_eq!(cause, LimitError::ExceedsBuffer);
    assert_eq!((original.batch, original.buffer), (2, 4));
    assert!(!pending.is_empty());
    let accepted = pending.buffer(10).try_apply(original).unwrap();
    assert_eq!((accepted.batch, accepted.buffer), (9, 10));
}

#[derive(ergonomics::Validated, ergonomics::Validate)]
#[validated(validate(positive), error = LimitError)]
#[validate(error = LimitError)]
struct Positive(#[validate(positive)] u16);

#[test]
fn checked_wrapper_construction_remains_a_separate_operation() {
    assert_eq!(Positive::new(0).err().unwrap().error(), &LimitError::Zero);
    let value = Positive::new(5).unwrap();
    assert!(value.validate().is_ok());
    assert_eq!(value.0, 5);
}
