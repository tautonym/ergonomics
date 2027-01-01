use super::{ContextError, LeafError};
use std::error::Error as StdError;
use std::fmt;

#[derive(Debug, ergonomics::Error)]
#[error(transparent)]
struct TransparentContext(#[from] ContextError);

#[derive(Debug, ergonomics::Error)]
#[error(transparent)]
struct TransparentLeaf {
    inner: LeafError,
}

#[test]
fn transparent_wrappers_forward_the_inner_source_chain_without_a_redundant_level() {
    let error = TransparentContext::from(ContextError {
        request: 3,
        cause: LeafError { code: 4 },
    });
    assert_eq!(error.to_string(), error.0.to_string());
    let source = error.source().expect("inner error's cause");
    assert!(!source.is::<ContextError>());
    assert!(std::ptr::eq(
        source.downcast_ref::<LeafError>().expect("leaf cause"),
        &error.0.cause,
    ));
    let error = TransparentLeaf {
        inner: LeafError { code: 10 },
    };
    assert_eq!(error.to_string(), "code 10");
    assert!(error.source().is_none());
}

#[derive(Debug)]
struct NumberError(u16);

impl fmt::Display for NumberError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, formatter)
    }
}

impl StdError for NumberError {}

#[derive(Debug, ergonomics::Error)]
#[error(transparent)]
struct TransparentNumber(#[from] NumberError);

#[test]
fn transparent_error_formatting_keeps_outer_width_alignment_and_sign() {
    let error = TransparentNumber::from(NumberError(42));
    assert_eq!(format!("{error:+08}"), format!("{:+08}", error.0));
    assert_eq!(format!("{error:*^12}"), format!("{:*^12}", error.0));
}
