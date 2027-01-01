//! Contextual decoding errors keep unknown caller input borrowed.

use super::{DecisionCode, DecisionCodeParseError};

/// Why an application decision cannot be decoded.
#[derive(Debug, ergonomics::Error)]
pub enum DecisionDecodeError<'a> {
    /// The input is neither a canonical code nor an explicitly declared alias.
    #[error("unknown decision code {value:?}: {cause}")]
    UnknownCode {
        /// Exact caller input, borrowed without copying or normalization.
        value: &'a str,
        /// The generated FromStr failure, retained as a concrete causal error.
        #[source]
        cause: DecisionCodeParseError,
    },
    /// Retry and Reject require a reason, including an explicitly empty one.
    #[error("decision {code} requires a reason")]
    MissingReason {
        /// The parsed tag, already canonicalized from any accepted alias.
        code: DecisionCode,
    },
    /// Acknowledge accepts no reason, including no explicitly empty one.
    #[error("decision {code} does not accept a reason")]
    UnexpectedReason {
        /// The parsed Acknowledge tag.
        code: DecisionCode,
    },
}
