//! Feature-selected declarations through a renamed dependency in no_std.

#![no_std]
#![deny(warnings)]
#![forbid(unsafe_code)]

pub mod config;
pub mod debug_adoption;
pub mod debug_formatting;
pub mod debug_presentation;
pub mod debug_variant_literals;
pub mod enums;
pub mod ergonomic_batch;
pub mod generics;
pub mod hygiene;
pub mod record_predicates;
pub mod records;
pub mod traits;
pub mod values;
