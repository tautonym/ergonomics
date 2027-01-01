//! Explicit source lookups stage typed patches before ordinary application.

#![deny(warnings)]
#![forbid(unsafe_code)]

#[path = "patch_lookup/basics.rs"]
mod basics;
#[path = "patch_lookup/composition.rs"]
mod composition;
#[path = "patch_lookup/generics.rs"]
mod generics;
#[path = "patch_lookup/hygiene.rs"]
mod hygiene;
#[path = "patch_lookup/order.rs"]
mod order;
#[path = "patch_lookup/ownership.rs"]
mod ownership;
