//! Ordered record checks through the public derive.

#![deny(warnings)]
#![forbid(unsafe_code)]

#[path = "record_validation/behavior.rs"]
mod behavior;
#[path = "record_validation/composition.rs"]
mod composition;
#[path = "record_validation/generics.rs"]
mod generics;
#[path = "record_validation/shapes.rs"]
mod shapes;
#[path = "record_validation/visibility.rs"]
mod visibility;
