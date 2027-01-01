//! Owned variant catalogs and declaration-order indexing through the public API.

#![deny(warnings)]
#![forbid(unsafe_code)]

#[path = "enum_catalog/basics.rs"]
mod basics;
#[path = "enum_catalog/composition.rs"]
mod composition;
#[path = "enum_catalog/generics.rs"]
mod generics;
#[path = "enum_catalog/hygiene.rs"]
mod hygiene;
#[path = "enum_catalog/ownership.rs"]
mod ownership;
