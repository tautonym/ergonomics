//! Native async extension contracts, exercised with real pending and cancellation.

#![deny(warnings)]
#![forbid(unsafe_code)]
#![forbid(async_fn_in_trait)]

#[path = "extensions_async/borrowing.rs"]
mod borrowing;
#[path = "extensions_async/dispatch.rs"]
mod dispatch;
#[path = "extensions_async/futures.rs"]
mod futures;
#[path = "extensions_async/generics.rs"]
mod generics;
#[path = "extensions_async/ownership.rs"]
mod ownership;
#[path = "extensions_async/polling.rs"]
mod polling;
#[path = "methods_async/support.rs"]
mod support;
