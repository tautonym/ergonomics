//! Shared construction and update rejection reasons.

/// Why a complete consumer policy cannot be accepted.
#[derive(Debug, PartialEq, Eq, ergonomics::Error)]
pub enum PolicyError {
    /// A batch must permit at least one handler invocation.
    #[error("max_records must be greater than zero")]
    ZeroRecords,
    /// The buffering policy must accommodate a full configured batch.
    #[error("buffer capacity {buffered} is smaller than batch limit {batch}")]
    BufferTooSmall {
        /// Proposed handler-call limit.
        batch: usize,
        /// Proposed buffered-record capacity.
        buffered: usize,
    },
    /// A positive payload budget is required by the consumer.
    #[error("max_bytes must be greater than zero")]
    ZeroBytes,
    /// The original delivery counts as an attempt.
    #[error("max_attempts must be greater than zero")]
    ZeroAttempts,
    /// Omission is valid; an explicitly supplied blank label is not.
    #[error("label must contain non-whitespace text")]
    BlankLabel,
}
