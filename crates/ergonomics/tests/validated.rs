//! Checked construction contracts exercised through the public facade.

#![deny(warnings)]
#![forbid(unsafe_code)]

#[path = "validated/borrowed.rs"]
mod borrowed;
#[path = "validated/composition.rs"]
mod composition;
#[path = "validated/errors.rs"]
mod errors;
#[path = "validated/generics.rs"]
mod generics;
#[path = "validated/ownership.rs"]
mod ownership;
#[path = "validated/pipeline.rs"]
mod pipeline;
