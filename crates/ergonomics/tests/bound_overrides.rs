#![deny(warnings)]
#![forbid(unsafe_code)]

use core::hash::{Hash, Hasher};
use std::hash::DefaultHasher;

fn clone_value<T: Clone>(value: &T) -> T {
    value.clone()
}

fn require_eq<T: Eq>() {}

fn hash_of<T: Hash + ?Sized>(value: &T) -> u64 {
    let mut state = DefaultHasher::new();
    value.hash(&mut state);
    state.finish()
}

#[path = "bound_overrides/capabilities.rs"]
mod capabilities;
#[path = "bound_overrides/private_policies.rs"]
mod private_policies;
#[path = "bound_overrides/qualified_and_self.rs"]
mod qualified_and_self;
