//! Predicate rules preserve borrowing, lazy failure, and explicit acceptance.

#![deny(warnings)]
#![forbid(unsafe_code)]

#[path = "record_predicates/behavior.rs"]
mod behavior;
#[path = "record_predicates/composition.rs"]
mod composition;
#[path = "record_predicates/types.rs"]
mod types;
