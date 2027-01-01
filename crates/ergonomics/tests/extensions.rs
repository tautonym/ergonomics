//! Contracts for related operations implemented through one local extension trait.

#![deny(warnings)]
#![forbid(unsafe_code)]

#[path = "extensions/attributes.rs"]
mod attributes;
#[path = "extensions/borrowing.rs"]
mod borrowing;
#[path = "extensions/dispatch.rs"]
mod dispatch;
#[path = "extensions/generics.rs"]
mod generics;
#[path = "extensions/ownership.rs"]
mod ownership;
#[path = "extensions/receivers.rs"]
mod receivers;
