//! Named hidden tuples, direct Display forwarding, and literal redaction.

#![forbid(unsafe_code)]
#![deny(warnings, unreachable_pub, missing_docs)]

#[path = "debug_presentation/bounds.rs"]
mod bounds;
#[path = "debug_presentation/display.rs"]
mod display;
#[path = "debug_presentation/named.rs"]
mod named;
#[path = "debug_presentation/unquoted.rs"]
mod unquoted;
