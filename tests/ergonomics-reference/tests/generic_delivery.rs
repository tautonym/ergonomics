#![deny(warnings)]
#![forbid(unsafe_code)]

#[path = "generic_delivery/encoding.rs"]
mod encoding;
#[path = "generic_delivery/generics.rs"]
mod generics;
#[path = "generic_delivery/limits.rs"]
mod limits;
#[path = "generic_delivery/ownership.rs"]
mod ownership;
#[path = "generic_delivery/polling.rs"]
mod polling;
#[path = "generic_delivery/support.rs"]
mod support;
