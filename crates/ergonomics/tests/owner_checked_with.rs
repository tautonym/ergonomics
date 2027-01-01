//! Consuming replacements validated against the owner's current state.

#![deny(warnings)]
#![forbid(unsafe_code)]

#[path = "owner_checked_with/basics.rs"]
mod basics;
#[path = "owner_checked_with/conditional.rs"]
mod conditional;
#[path = "owner_checked_with/effects.rs"]
mod effects;
#[path = "owner_checked_with/generics.rs"]
mod generics;
#[path = "owner_checked_with/hygiene.rs"]
mod hygiene;
#[path = "owner_checked_with/options.rs"]
mod options;
#[path = "owner_checked_with/support.rs"]
mod support;
