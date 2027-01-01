//! Contracts for selected typed patches and owned checked updates.

#![deny(warnings)]
#![forbid(unsafe_code)]

#[path = "patches/basics.rs"]
mod basics;
#[path = "patches/borrowing.rs"]
mod borrowing;
#[path = "patches/errors.rs"]
mod errors;
#[path = "patches/generics.rs"]
mod generics;
#[path = "patches/hygiene.rs"]
mod hygiene;
#[path = "patches/optional.rs"]
mod optional;
#[path = "patches/ownership.rs"]
mod ownership;
#[path = "patches/validation.rs"]
mod validation;
