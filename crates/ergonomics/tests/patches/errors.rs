use std::error::Error;
use std::fmt;

struct OpaqueError(u8);

#[derive(ergonomics::Patch)]
#[patch(validate = Self::validate, error = OpaqueError)]
struct OpaqueOwner {
    #[patch]
    value: u8,
}

impl OpaqueOwner {
    fn validate(&self) -> Result<(), OpaqueError> {
        if self.value > 0 {
            Ok(())
        } else {
            Err(OpaqueError(self.value))
        }
    }
}

#[test]
fn validation_does_not_require_errors_to_implement_debug_display_or_error() {
    let rejected = match OpaqueOwnerPatch::new()
        .value(0)
        .try_apply(OpaqueOwner { value: 3 })
    {
        Ok(_) => panic!("zero must be rejected"),
        Err(rejected) => rejected,
    };
    assert_eq!(rejected.error().0, 0);
    assert_eq!(rejected.original().value, 3);
    let (original, patch, error) = rejected.into_parts();
    assert_eq!(error.0, 0);
    assert!(!patch.is_empty());
    let accepted = match patch.value(4).try_apply(original) {
        Ok(accepted) => accepted,
        Err(_) => panic!("positive value must be accepted"),
    };
    assert_eq!(accepted.value, 4);
}

#[derive(Debug)]
struct Cause(u8);

impl fmt::Display for Cause {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "rejected level {}", self.0)
    }
}

impl Error for Cause {}

struct Secret(String);

#[derive(ergonomics::Patch)]
#[patch(validate = Self::validate, error = Cause)]
struct Protected {
    #[patch]
    level: u8,
    secret: Secret,
}

impl Protected {
    fn validate(&self) -> Result<(), Cause> {
        if self.level == 0 {
            Err(Cause(self.level))
        } else {
            Ok(())
        }
    }
}

#[test]
fn error_formatting_and_source_need_only_the_configured_error_capabilities() {
    let rejected = ProtectedPatch::new()
        .level(0)
        .try_apply(Protected {
            level: 2,
            secret: Secret("private token".into()),
        })
        .err()
        .expect("zero must be rejected");

    assert_eq!(rejected.to_string(), "rejected level 0");
    let debug = format!("{rejected:?}");
    assert!(debug.contains("Cause(0)"));
    assert!(!debug.contains("private token"));
    assert_eq!(rejected.original().secret.0, "private token");

    let source = rejected
        .source()
        .expect("the configured cause is the source");
    let cause = source.downcast_ref::<Cause>().expect("same concrete cause");
    assert!(std::ptr::eq(cause, rejected.error()));
    assert_eq!(cause.0, 0);
}

#[test]
fn accepted_checked_updates_do_not_need_the_owner_or_patch_to_implement_debug() {
    let owner = ProtectedPatch::new()
        .level(3)
        .try_apply(Protected {
            level: 1,
            secret: Secret("retained token".into()),
        })
        .expect("only Cause needs Debug for this Result helper");
    assert_eq!(owner.level, 3);
    assert_eq!(owner.secret.0, "retained token");
}
