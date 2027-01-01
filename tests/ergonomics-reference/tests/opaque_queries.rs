#![deny(warnings)]
#![forbid(unsafe_code)]

#[path = "opaque_queries/borrowing.rs"]
mod borrowing;
#[path = "opaque_queries/selection.rs"]
mod selection;
#[path = "opaque_queries/state.rs"]
mod state;
#[path = "opaque_queries/support.rs"]
mod support;
