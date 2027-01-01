//! Exact variant diagnostics without examining hidden payloads.

#![forbid(unsafe_code)]
#![deny(warnings, unreachable_pub, missing_docs)]

#[path = "debug_variant_literals/bounds.rs"]
mod bounds;
#[path = "debug_variant_literals/effects.rs"]
mod effects;
#[path = "debug_variant_literals/parity.rs"]
mod parity;
#[path = "debug_variant_literals/policies.rs"]
mod policies;
