use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

struct Resource {
    value: Box<u8>,
    drops: Arc<AtomicUsize>,
}

impl Drop for Resource {
    fn drop(&mut self) {
        self.drops.fetch_add(1, Ordering::SeqCst);
    }
}

#[path = "variants/composition.rs"]
mod composition;
#[path = "variants/drop_owners.rs"]
mod drop_owners;
#[path = "variants/generics.rs"]
mod generics;
#[path = "variants/names_and_visibility.rs"]
mod names_and_visibility;
#[path = "variants/ownership.rs"]
mod ownership;
#[path = "variants/shapes.rs"]
mod shapes;
