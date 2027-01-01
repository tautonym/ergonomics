use ergonomics_reference::error_boundary::{submit, InvalidInput, RequestError};
use std::cell::Cell;
use std::error::Error as StdError;
use std::io;

#[test]
fn operational_failure_retains_the_original_cause_and_completed_effects() {
    let calls = Cell::new(0);
    let error = submit("events", "8", |_| {
        calls.set(calls.get() + 1);
        Err(io::Error::new(io::ErrorKind::BrokenPipe, "writer closed"))
    })
    .unwrap_err();
    assert_eq!(calls.get(), 1);
    assert_eq!(error.to_string(), "request write failed: writer closed");
    let RequestError::Storage(inner) = &error else {
        panic!("operational error variant");
    };
    let cause = error.source().unwrap().downcast_ref::<io::Error>().unwrap();
    assert!(std::ptr::eq(cause, inner));
    assert_eq!(cause.kind(), io::ErrorKind::BrokenPipe);
}

#[test]
fn domain_information_can_be_converted_directly_without_becoming_an_error_source() {
    let input = String::from(" ");
    let error = RequestError::from(InvalidInput::Topic(input.as_str()));
    assert!(error.source().is_none());
    let RequestError::Invalid(InvalidInput::Topic(value)) = error else {
        panic!("domain conversion");
    };
    assert!(std::ptr::eq(value, input.as_str()));
}
