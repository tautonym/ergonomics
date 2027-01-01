//! Opaque extension contracts retain native trait capabilities and captures.

#![deny(warnings)]
#![forbid(unsafe_code)]
#![forbid(async_fn_in_trait)]

#[path = "extensions_opaque/async_payload.rs"]
mod async_payload;
#[path = "extensions_opaque/futures.rs"]
mod futures;
#[path = "extensions_opaque/iterators.rs"]
mod iterators;
#[path = "extensions_opaque/nested.rs"]
mod nested;
#[path = "methods_async/support.rs"]
mod support;
