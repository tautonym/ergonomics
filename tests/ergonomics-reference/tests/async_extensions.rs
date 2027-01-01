#![deny(warnings)]
#![forbid(unsafe_code)]

#[path = "async_extensions/cancellation.rs"]
mod cancellation;
#[path = "async_extensions/generics.rs"]
mod generics;
#[path = "async_extensions/polling.rs"]
mod polling;
#[path = "async_extensions/recovery.rs"]
mod recovery;
#[path = "async_extensions/support.rs"]
mod support;
