#![deny(warnings)]
#![forbid(unsafe_code)]

#[path = "methods_generic/async_methods.rs"]
mod async_methods;
#[path = "methods_generic/bounds.rs"]
mod bounds;
#[path = "methods_generic/higher_ranked.rs"]
mod higher_ranked;
#[path = "methods_generic/lifetimes.rs"]
mod lifetimes;
#[path = "methods_generic/parameters.rs"]
mod parameters;
#[path = "methods_generic/raw_lifetimes.rs"]
mod raw_lifetimes;
#[path = "methods_generic/receivers.rs"]
mod receivers;
#[path = "methods_generic/specializations.rs"]
mod specializations;
#[path = "methods_async/support.rs"]
mod support;
