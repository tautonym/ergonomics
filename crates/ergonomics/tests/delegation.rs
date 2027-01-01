//! Contracts for selected operation delegation through ordinary method signatures.
#![forbid(unsafe_code)]

#[path = "delegation/async_support.rs"]
mod async_support;
#[path = "delegation/asynchronous.rs"]
mod asynchronous;
#[path = "delegation/attributes.rs"]
mod attributes;
#[path = "delegation/basics.rs"]
mod basics;
#[path = "delegation/generics.rs"]
mod generics;
#[path = "delegation/paths.rs"]
mod paths;

#[path = "delegation/async_ownership.rs"]
mod async_ownership;
