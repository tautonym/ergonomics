use std::cell::Cell;
use std::fmt;

pub struct Unformatted(pub String);

pub struct PanicDebug<'a>(pub &'a Cell<usize>);

impl fmt::Debug for PanicDebug<'_> {
    fn fmt(&self, _: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.set(self.0.get() + 1);
        panic!("redacted values must never be formatted");
    }
}

#[derive(ergonomics::Debug)]
#[debug(explicit)]
pub struct Credentials<T> {
    #[debug(redact)]
    pub token: T,
    #[debug(show)]
    pub attempts: u8,
}

#[test]
fn redaction_needs_no_debug_and_preserves_the_value() {
    let value = Credentials {
        token: Unformatted("CANARY-credential".into()),
        attempts: 3,
    };
    assert_eq!(
        format!("{value:?}"),
        "Credentials { token: \"[redacted]\", attempts: 3 }"
    );
    let pretty = format!("{value:#?}");
    assert!(pretty.contains("token: \"[redacted]\""));
    assert!(!pretty.contains("CANARY"));
    assert_eq!(value.token.0, "CANARY-credential");
    assert_eq!(value.attempts, 3);
}

#[test]
fn redaction_never_invokes_the_inner_formatter() {
    let calls = Cell::new(0);
    let value = Credentials {
        token: PanicDebug(&calls),
        attempts: 2,
    };
    assert!(format!("{value:?}").contains("[redacted]"));
    assert!(format!("{value:#?}").contains("[redacted]"));
    assert_eq!(calls.get(), 0);
}

#[derive(ergonomics::Debug)]
pub struct Optional<T> {
    #[debug(redact)]
    pub token: Option<T>,
}

#[test]
fn redaction_hides_option_presence() {
    let some = Optional {
        token: Some(Unformatted("CANARY-present".into())),
    };
    let none: Optional<Unformatted> = Optional { token: None };
    assert_eq!(format!("{some:?}"), format!("{none:?}"));
    assert_eq!(format!("{some:#?}"), format!("{none:#?}"));
    assert!(some.token.is_some());
    assert!(none.token.is_none());
}

#[derive(ergonomics::Debug)]
pub struct Marker<T>(#[debug(redact = "[credential\n\"value\"]")] pub T);

#[test]
fn custom_marker_is_a_debug_string_literal() {
    let value = Marker(Unformatted("CANARY".into()));
    assert_eq!(
        format!("{value:?}"),
        format!("Marker({:?})", "[credential\n\"value\"]")
    );
    assert_eq!(value.0 .0, "CANARY");
}

#[derive(ergonomics::Debug)]
#[debug(explicit)]
pub enum Session<T> {
    Ready,
    Active {
        #[debug(redact)]
        token: T,
        #[debug(show)]
        retries: u8,
    },
    Rejected(#[debug(redact)] T),
}

#[test]
fn enum_policies_hide_payloads_but_retain_variant_identity() {
    let calls = Cell::new(0);
    let ready: Session<PanicDebug<'_>> = Session::Ready;
    let active = Session::Active {
        token: PanicDebug(&calls),
        retries: 4,
    };
    let rejected = Session::Rejected(PanicDebug(&calls));
    assert_eq!(format!("{ready:?}"), "Ready");
    assert_eq!(
        format!("{active:?}"),
        "Active { token: \"[redacted]\", retries: 4 }"
    );
    assert_eq!(format!("{rejected:?}"), "Rejected(\"[redacted]\")");
    assert_eq!(calls.get(), 0);
    let Session::Active { token, retries } = active else {
        panic!("active variant is retained")
    };
    assert!(core::ptr::eq(token.0, &calls));
    assert_eq!(retries, 4);
}

#[derive(ergonomics::Debug, ergonomics::Error)]
#[debug(explicit)]
#[error("request rejected with status {status}")]
pub struct RequestError<T> {
    #[debug(redact)]
    pub credential: T,
    #[debug(show)]
    pub status: u16,
}

#[test]
fn debug_composes_with_error_without_formatting_the_secret() {
    let error = RequestError {
        credential: Unformatted("CANARY".into()),
        status: 403,
    };
    assert_eq!(error.to_string(), "request rejected with status 403");
    assert!(!format!("{error:?}").contains("CANARY"));
    assert!(std::error::Error::source(&error).is_none());
    assert_eq!(error.credential.0, "CANARY");
}
