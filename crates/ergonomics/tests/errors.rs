#[derive(Debug, ergonomics::Error)]
#[error("code {code}")]
struct LeafError {
    code: u16,
}

#[derive(Debug, ergonomics::Error)]
#[error("request {request}: {cause}")]
struct ContextError {
    request: u64,
    #[source]
    cause: LeafError,
}

#[path = "errors/contracts.rs"]
mod contracts;
#[path = "errors/ownership.rs"]
mod ownership;
#[path = "errors/recursive_and_empty.rs"]
mod recursive_and_empty;
#[path = "errors/source_types.rs"]
mod source_types;
#[path = "errors/transparency.rs"]
mod transparency;
