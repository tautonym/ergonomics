//! Authored opaque returns on the original function and its inherent method.

#![deny(warnings)]
#![forbid(unsafe_code)]

#[path = "methods_opaque/async_payload.rs"]
mod async_payload;
#[path = "methods_opaque/captures.rs"]
mod captures;
#[path = "methods_opaque/futures.rs"]
mod futures;
#[path = "methods_opaque/generics.rs"]
mod generics;
#[path = "methods_opaque/iterators.rs"]
mod iterators;
#[path = "methods_opaque/nested.rs"]
mod nested;
#[path = "methods_async/support.rs"]
mod support;
