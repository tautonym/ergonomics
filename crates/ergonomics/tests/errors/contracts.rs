use super::{ContextError, LeafError};
use std::error::Error as StdError;
use std::io;

#[test]
fn contextual_errors_expose_the_explicit_cause_without_changing_its_identity() {
    let error = ContextError {
        request: 42,
        cause: LeafError { code: 7 },
    };
    assert_eq!(error.to_string(), "request 42: code 7");
    let cause = error.source().expect("selected cause");
    let leaf = cause.downcast_ref::<LeafError>().expect("original type");
    assert!(std::ptr::eq(leaf, &error.cause));
    assert_eq!(leaf.code, 7);
    assert!(cause.source().is_none());
}

#[derive(Debug, ergonomics::Error)]
#[error("closed")]
struct Closed;

#[derive(Debug, ergonomics::Error)]
#[error("empty tuple")]
struct EmptyTuple();

#[derive(Debug, ergonomics::Error)]
#[error("empty record")]
struct EmptyRecord {}

#[derive(Debug, ergonomics::Error)]
#[error("{0} at {1}")]
struct TupleContext(&'static str, usize);

#[test]
fn all_struct_shapes_implement_the_standard_error_contract() {
    let errors: [&dyn StdError; 4] = [
        &Closed,
        &EmptyTuple(),
        &EmptyRecord {},
        &TupleContext("bad", 4),
    ];
    let messages: Vec<_> = errors.iter().map(ToString::to_string).collect();
    assert_eq!(
        messages,
        ["closed", "empty tuple", "empty record", "bad at 4"]
    );
    assert!(errors.iter().all(|error| error.source().is_none()));
}

#[derive(Debug, ergonomics::Error)]
#[error("{source}")]
struct UnselectedSource {
    source: String,
}

#[test]
fn a_field_named_source_does_not_implicitly_become_a_cause() {
    let error = UnselectedSource {
        source: String::from("source is ordinary context"),
    };
    assert_eq!(error.to_string(), "source is ordinary context");
    assert!(error.source().is_none());
}

#[derive(Debug, ergonomics::Error)]
#[error("write failed: {0}")]
struct WriteError(#[from] io::Error);

fn write_failure() -> Result<(), WriteError> {
    Err(io::Error::new(io::ErrorKind::BrokenPipe, "peer left"))?;
    Ok(())
}

#[test]
fn selected_from_conversion_works_with_question_mark_and_preserves_the_source() {
    let error = write_failure().expect_err("simulated I/O failure");
    assert_eq!(error.to_string(), "write failed: peer left");
    let cause = error.source().expect("from implies source");
    let io_error = cause.downcast_ref::<io::Error>().expect("I/O cause");
    assert_eq!(io_error.kind(), io::ErrorKind::BrokenPipe);
    assert!(std::ptr::eq(io_error, &error.0));
}

#[derive(Debug, ergonomics::Error)]
#[error("operation failed: {cause}")]
struct NamedFrom {
    #[from]
    #[source]
    cause: LeafError,
}

#[test]
fn named_single_field_conversions_accept_an_explicit_source_annotation() {
    let error = NamedFrom::from(LeafError { code: 12 });
    assert_eq!(error.to_string(), "operation failed: code 12");
    let cause = error.source().expect("selected cause");
    assert!(std::ptr::eq(
        cause.downcast_ref::<LeafError>().expect("leaf"),
        &error.cause,
    ));
}

#[derive(Debug, ergonomics::Error)]
enum OperationError {
    #[error("unavailable")]
    Unavailable,
    #[error("request {request}: {cause}")]
    Request {
        request: u64,
        #[source]
        cause: LeafError,
    },
    #[error("storage: {0}")]
    Storage(#[from] io::Error),
    #[error(transparent)]
    External(#[from] ContextError),
    #[error("empty tuple")]
    EmptyTuple(),
    #[error("empty record")]
    EmptyRecord {},
}

#[test]
fn enum_messages_sources_and_selected_conversions_are_variant_specific() {
    assert_eq!(OperationError::Unavailable.to_string(), "unavailable");
    assert!(OperationError::Unavailable.source().is_none());
    let error = OperationError::Request {
        request: 8,
        cause: LeafError { code: 9 },
    };
    assert_eq!(error.to_string(), "request 8: code 9");
    let OperationError::Request { cause, .. } = &error else {
        panic!("expected request error");
    };
    assert!(std::ptr::eq(
        error
            .source()
            .expect("request cause")
            .downcast_ref::<LeafError>()
            .expect("leaf"),
        cause,
    ));

    let error = OperationError::from(io::Error::new(io::ErrorKind::TimedOut, "deadline"));
    assert!(matches!(error, OperationError::Storage(_)));
    assert_eq!(error.to_string(), "storage: deadline");
    assert!(error.source().expect("I/O source").is::<io::Error>());

    let error = OperationError::from(ContextError {
        request: 5,
        cause: LeafError { code: 6 },
    });
    assert!(matches!(error, OperationError::External(_)));
    assert_eq!(error.to_string(), "request 5: code 6");
    assert!(error.source().expect("transparent chain").is::<LeafError>());
    assert_eq!(OperationError::EmptyTuple().to_string(), "empty tuple");
    assert_eq!(OperationError::EmptyRecord {}.to_string(), "empty record");
}
