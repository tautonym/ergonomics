//! Contracts for free functions with generated inherent method call syntax.

#![deny(warnings)]
#![forbid(unsafe_code)]

#[path = "methods/attributes.rs"]
mod attributes;
#[path = "methods/borrowing.rs"]
mod borrowing;
#[path = "methods/dispatch.rs"]
mod dispatch;
#[path = "methods/generics.rs"]
mod generics;
#[path = "methods/ownership.rs"]
mod ownership;
#[path = "methods/receivers.rs"]
mod receivers;
