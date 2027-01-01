//! Selected trait methods preserve authored signatures and ordinary Rust lookup.
#![forbid(unsafe_code)]

#[path = "trait_delegation/associated.rs"]
mod associated;
#[path = "delegation/async_support.rs"]
mod async_support;
#[path = "trait_delegation/asynchronous.rs"]
mod asynchronous;
#[path = "trait_delegation/basics.rs"]
mod basics;
#[path = "trait_delegation/conditional.rs"]
mod conditional;
#[path = "trait_delegation/ownership.rs"]
mod ownership;
#[path = "trait_delegation/paths.rs"]
mod paths;
#[path = "trait_delegation/promoted_trait_impl.rs"]
mod promoted_trait_impl;
