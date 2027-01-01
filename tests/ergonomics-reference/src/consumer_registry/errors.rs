//! Concrete causes remain available through ordinary Error source chains.

use super::{ConsumerName, ConsumerNameRejection};
use crate::consumer::ConsumerError;

/// Registration, lookup, or existing consumer processing rejected an input.
#[derive(Debug, ergonomics::Error)]
pub enum RegistryError {
    /// Validation failed before lookup, registration, or handler invocation.
    #[error("invalid consumer name: {0}")]
    InvalidName(#[from] ConsumerNameRejection),
    /// A canonical name is already registered. The previous topic is retained.
    #[error("consumer {name} is already registered")]
    DuplicateName {
        /// The normalized name from the rejected registration.
        name: ConsumerName,
    },
    /// A valid canonical lookup key has no registration.
    #[error("consumer {name} is not registered")]
    UnknownName {
        /// The normalized attempted lookup name.
        name: ConsumerName,
    },
    /// The unchanged batch processor rejected its options or input metadata.
    #[error("consumer batch is invalid: {0}")]
    Consumer(#[from] ConsumerError),
}
