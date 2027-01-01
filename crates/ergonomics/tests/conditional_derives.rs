//! Compiler-selected declarations through the public derive entry points.

#![deny(warnings)]
#![forbid(unsafe_code)]

#[path = "conditional_derives/formatting.rs"]
pub mod formatting;
#[path = "conditional_derives/generics.rs"]
pub mod generics;
#[path = "conditional_derives/records.rs"]
pub mod records;
#[path = "conditional_derives/shapes.rs"]
pub mod shapes;
#[path = "conditional_derives/traits.rs"]
pub mod traits;
