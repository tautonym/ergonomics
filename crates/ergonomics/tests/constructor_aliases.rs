//! Result aliases retain constructor contracts and ordinary Rust ownership.
#![forbid(unsafe_code)]

#[path = "constructor_aliases/borrows.rs"]
mod borrows;
#[path = "constructor_aliases/generics.rs"]
mod generics;
#[path = "constructor_aliases/opaque.rs"]
mod opaque;
#[path = "constructor_aliases/ownership.rs"]
mod ownership;
#[path = "constructor_aliases/shapes.rs"]
mod shapes;
#[path = "constructor_aliases/timing.rs"]
mod timing;
