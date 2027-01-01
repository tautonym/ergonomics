//! Adoption coverage for private summaries, tuple flattening and silent omission.

#![forbid(dead_code, unsafe_code)]
#![deny(warnings, unreachable_pub, missing_docs)]

#[path = "debug_adoption/callbacks.rs"]
mod callbacks;
#[path = "debug_adoption/omission.rs"]
mod omission;
#[path = "debug_adoption/tuples.rs"]
mod tuples;
