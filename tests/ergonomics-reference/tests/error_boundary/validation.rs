use ergonomics_reference::error_boundary::{submit, InvalidInput, RequestError};
use std::cell::Cell;
use std::error::Error as StdError;

#[test]
fn success_preserves_the_borrowed_topic_and_calls_the_writer_once() {
    let topic = String::from(" events ");
    let calls = Cell::new(0);
    let request = submit(topic.as_str(), "32", |request| {
        calls.set(calls.get() + 1);
        assert_eq!(request.topic(), " events ");
        assert_eq!(request.limit().get(), 32);
        Ok(())
    })
    .unwrap();
    assert_eq!(calls.get(), 1);
    assert!(std::ptr::eq(request.topic(), topic.as_str()));
}

#[test]
fn topic_validation_precedes_limit_parsing_and_the_writer() {
    let topic = String::from(" \t");
    let error = submit(topic.as_str(), "invalid", |_| {
        panic!("no write on rejection")
    })
    .unwrap_err();
    assert!(error.source().is_none());
    let RequestError::Invalid(InvalidInput::Topic(value)) = error else {
        panic!("the first validation failure must win");
    };
    assert!(std::ptr::eq(value, topic.as_str()));
}

#[test]
fn invalid_limits_preserve_input_without_creating_a_source_chain() {
    for input in ["0", "-1", "65536", "not-a-number", " 2", ""] {
        let error = submit("events", input, |_| panic!("no write on rejection")).unwrap_err();
        assert!(error.source().is_none());
        let RequestError::Invalid(InvalidInput::Limit(value)) = error else {
            panic!("invalid limit payload");
        };
        assert!(std::ptr::eq(value, input));
    }
}

#[test]
fn nonzero_u16_boundaries_and_the_authored_parser_policy_are_retained() {
    for (input, expected) in [("1", 1), ("65535", u16::MAX), ("+2", 2)] {
        let request = submit("events", input, |_| Ok(())).unwrap();
        assert_eq!(request.limit().get(), expected);
    }
}

#[test]
fn leaf_errors_borrow_input_and_leave_diagnostics_visible() {
    let input = String::from("not-a-count");
    let error = submit("events", input.as_str(), |_| Ok(())).unwrap_err();
    let standard: &dyn StdError = &error;
    assert_eq!(
        standard.to_string(),
        "invalid request: limit must be an integer in 1..=65535: \"not-a-count\"",
    );
    assert!(standard.source().is_none());
    assert!(format!("{error:?}").contains("not-a-count"));
}
