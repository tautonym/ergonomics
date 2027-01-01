#![deny(warnings)]
#![forbid(unsafe_code)]

#[path = "debug_policies/bounds.rs"]
mod bounds;
#[path = "debug_policies/failures.rs"]
mod failures;
#[path = "debug_policies/formatting.rs"]
mod formatting;
#[path = "debug_policies/order.rs"]
mod order;
#[path = "debug_policies/paths.rs"]
mod paths;
#[path = "debug_policies/shapes.rs"]
mod shapes;
