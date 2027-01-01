//! Borrowed pinned delegation through authored, safe projection functions.
#![forbid(unsafe_code)]

#[path = "delegation/async_support.rs"]
mod async_support;
#[path = "pinned_delegation/asynchronous.rs"]
mod asynchronous;
#[path = "pinned_delegation/mixed.rs"]
mod mixed;
#[path = "pinned_delegation/mixed_support.rs"]
mod mixed_support;
#[path = "pinned_delegation/paths.rs"]
mod paths;
#[path = "pinned_delegation/shared.rs"]
mod shared;
