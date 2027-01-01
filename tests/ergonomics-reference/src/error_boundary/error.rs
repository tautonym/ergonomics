use std::io;

/// Borrowed validation information; this payload deliberately is not an Error.
#[derive(Debug, PartialEq, Eq, ergonomics::Display)]
pub enum InvalidInput<'input> {
    /// A whitespace-only topic, preserved exactly.
    #[display("topic must not be blank: {0:?}")]
    Topic(&'input str),
    /// Input rejected by the nonzero `u16` limit contract, preserved exactly.
    #[display("limit must be an integer in 1..=65535: {0:?}")]
    Limit(&'input str),
}

/// Either a leaf validation error or an operation with a retained I/O cause.
#[derive(Debug, ergonomics::Error)]
pub enum RequestError<'input> {
    /// Convert domain information without treating it as a causal error.
    #[error("invalid request: {0}")]
    Invalid(#[from(no_source)] InvalidInput<'input>),
    /// Convert and retain the original operational cause.
    #[error("request write failed: {0}")]
    Storage(#[from] io::Error),
}
