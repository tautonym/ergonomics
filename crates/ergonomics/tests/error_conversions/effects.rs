use std::cell::Cell;
use std::error::Error as StdError;
use std::fmt;
use std::ops::Deref;
use std::rc::Rc;

#[derive(Debug, Default)]
struct Calls {
    source: Cell<usize>,
    deref: Cell<usize>,
    display: Cell<usize>,
}

#[derive(Debug)]
struct Observed(Rc<Calls>);

impl fmt::Display for Observed {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.display.set(self.0.display.get() + 1);
        formatter.write_str("visible payload")
    }
}

impl StdError for Observed {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        self.0.source.set(self.0.source.get() + 1);
        None
    }
}

impl Deref for Observed {
    type Target = Calls;

    fn deref(&self) -> &Self::Target {
        self.0.deref.set(self.0.deref.get() + 1);
        &self.0
    }
}

#[derive(Debug, ergonomics::Error)]
#[error("wrapper: {0}")]
struct Wrapper(#[from(no_source)] Observed);

#[test]
fn conversion_and_source_queries_do_not_call_payload_traits() {
    let calls = Rc::new(Calls::default());
    let error = Wrapper::from(Observed(Rc::clone(&calls)));
    for _ in 0..3 {
        assert!(error.source().is_none());
    }
    assert_eq!(calls.source.get(), 0);
    assert_eq!(calls.deref.get(), 0);
    assert_eq!(calls.display.get(), 0);

    assert!(error.0.source().is_none());
    assert_eq!(calls.source.get(), 1);
}

#[test]
fn no_source_does_not_redact_or_suppress_authored_formatting() {
    let calls = Rc::new(Calls::default());
    let error = Wrapper::from(Observed(Rc::clone(&calls)));
    assert_eq!(error.to_string(), "wrapper: visible payload");
    assert_eq!(calls.display.get(), 1);
    assert_eq!(calls.source.get(), 0);
    assert_eq!(calls.deref.get(), 0);
}

#[derive(ergonomics::Debug, ergonomics::Error)]
#[debug(explicit)]
#[error("no payload formatting")]
struct Quiet(
    #[from(no_source)]
    #[debug(redact)]
    Observed,
);

#[test]
fn diagnostic_redaction_is_an_independent_explicit_choice() {
    let calls = Rc::new(Calls::default());
    let error = Quiet::from(Observed(Rc::clone(&calls)));
    assert_eq!(error.to_string(), "no payload formatting");
    assert_eq!(format!("{error:?}"), "Quiet(\"[redacted]\")");
    assert!(error.source().is_none());
    assert_eq!(calls.display.get(), 0);
    assert_eq!(calls.source.get(), 0);
    assert_eq!(calls.deref.get(), 0);
    assert!(Rc::ptr_eq(&error.0 .0, &calls));
}
