//! Explicit string-code contracts, independent from the macro implementation.

#![deny(warnings)]
#![forbid(unsafe_code)]

#[path = "enum_codes/basics.rs"]
mod basics;
#[path = "enum_codes/composition.rs"]
mod composition;
#[path = "enum_codes/errors.rs"]
mod errors;
#[path = "enum_codes/formatting.rs"]
mod formatting;
#[path = "enum_codes/generics.rs"]
mod generics;
#[path = "enum_codes/ownership.rs"]
mod ownership;
