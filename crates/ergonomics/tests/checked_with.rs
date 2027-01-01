//! Checked consuming replacement through the public derive.

#![deny(warnings)]
#![forbid(unsafe_code)]

#[path = "checked_with/basics.rs"]
mod basics;
#[path = "checked_with/effects.rs"]
mod effects;
#[path = "checked_with/generics.rs"]
mod generics;
#[path = "checked_with/hygiene.rs"]
mod hygiene;
#[path = "checked_with/options.rs"]
mod options;
#[path = "checked_with/support.rs"]
mod support;
