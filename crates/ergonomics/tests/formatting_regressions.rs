//! Regression cases found while reviewing the generated generic predicates.

use core::fmt;
use core::marker::PhantomData;
use std::error::Error as _;

mod other {
    use core::{error::Error, fmt};

    // This marker is deliberately used only to constrain the Error impl;
    // Rust's dead-code analysis does not count that bound-only use.
    #[allow(dead_code)]
    pub trait Allowed {}

    pub struct Payload;
    impl Allowed for Payload {}

    pub struct Failure<T>(pub T);

    impl<T> fmt::Debug for Failure<T> {
        fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            formatter.write_str("Failure")
        }
    }

    impl<T> fmt::Display for Failure<T> {
        fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            formatter.write_str("inner failure")
        }
    }

    // Formatting alone deliberately cannot imply this additional requirement.
    impl<T: Allowed> Error for Failure<T> {}
}

#[derive(ergonomics::Error)]
#[error("outer failure")]
struct Failure<T> {
    #[source]
    cause: other::Failure<T>,
}

impl<T> fmt::Debug for Failure<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Failure")
    }
}

#[test]
fn a_qualified_type_with_the_same_name_is_not_a_recursive_owner() {
    let error = Failure {
        cause: other::Failure(other::Payload),
    };
    let source = error.source().expect("qualified source");
    assert!(std::ptr::eq(
        source
            .downcast_ref::<other::Failure<other::Payload>>()
            .expect("original qualified source type"),
        &error.cause,
    ));
}

trait SelectSource {
    type Cause;
}

#[derive(ergonomics::Error)]
#[error("associated failure")]
struct Projection<T> {
    #[source]
    cause: <Self as SelectSource>::Cause,
    marker: PhantomData<T>,
}

impl<T> SelectSource for Projection<T> {
    type Cause = other::Failure<T>;
}

impl<T> fmt::Debug for Projection<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Projection")
    }
}

#[test]
fn an_associated_source_qualified_by_self_keeps_its_actual_error_requirement() {
    let error = Projection::<other::Payload> {
        cause: other::Failure(other::Payload),
        marker: PhantomData,
    };
    assert_eq!(error.to_string(), "associated failure");
    assert!(error
        .source()
        .expect("projected source")
        .is::<other::Failure<other::Payload>>());
}
