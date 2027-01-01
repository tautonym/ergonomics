//! Associated constructors keep owner and method generic arguments separate.
#![forbid(unsafe_code)]

#[path = "generic_constructors/borrows.rs"]
mod borrows;
#[path = "generic_constructors/bounds.rs"]
mod bounds;
#[path = "generic_constructors/defaults.rs"]
mod defaults;
#[path = "generic_constructors/opaque.rs"]
mod opaque;
#[path = "generic_constructors/ownership.rs"]
mod ownership;
#[path = "generic_constructors/parameters.rs"]
mod parameters;
#[path = "generic_constructors/promoted_apit_generic.rs"]
mod promoted_apit_generic;
#[path = "generic_constructors/promoted_generic_method.rs"]
mod promoted_generic_method;
