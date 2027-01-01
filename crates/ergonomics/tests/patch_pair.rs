//! Direct dispatch preserves parsing, ownership, and explicit update boundaries.

#![deny(warnings)]
#![forbid(unsafe_code)]

#[path = "patch_pair/basics.rs"]
mod basics;
#[path = "patch_pair/effects.rs"]
mod effects;
#[path = "patch_pair/generics.rs"]
mod generics;
