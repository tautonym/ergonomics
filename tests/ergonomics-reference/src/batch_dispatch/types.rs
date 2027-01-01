/// A candidate batch failed validation; the queue remains unchanged.
#[derive(Debug, PartialEq, Eq, ergonomics::Error)]
pub enum BatchError {
    /// No messages can be accepted with this limit.
    #[error("batch limit must be positive")]
    ZeroLimit,
    /// The iterator produced no messages.
    #[error("batch is empty")]
    EmptyBatch,
    /// An encoded message was empty or contained only whitespace.
    #[error("encoded message {index} is blank")]
    BlankMessage {
        /// Zero-based position inside the candidate batch.
        index: usize,
    },
    /// The iterator exceeded the supplied limit.
    #[error("batch exceeds the limit of {limit} messages")]
    TooMany {
        /// Maximum number of accepted messages.
        limit: usize,
    },
}
