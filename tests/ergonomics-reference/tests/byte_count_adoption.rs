#![deny(warnings)]
#![forbid(unsafe_code)]

use ergonomics_reference::adoption::byte_count::{adapted, original};

#[path = "byte_count_adoption/arithmetic.rs"]
mod arithmetic;
#[path = "byte_count_adoption/contracts.rs"]
mod contracts;
#[path = "byte_count_adoption/conversions.rs"]
mod conversions;
#[path = "byte_count_adoption/support.rs"]
mod support;
