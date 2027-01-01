use std::cell::Cell;
use std::rc::Rc;

struct MoveOnly {
    bytes: Box<[u8]>,
    drops: Rc<Cell<usize>>,
}

impl Drop for MoveOnly {
    fn drop(&mut self) {
        self.drops.set(self.drops.get() + 1);
    }
}

fn payload(drops: &Rc<Cell<usize>>) -> MoveOnly {
    MoveOnly {
        bytes: vec![1, 2, 3].into_boxed_slice(),
        drops: Rc::clone(drops),
    }
}

#[path = "constructor_generics/borrowed_inputs.rs"]
mod borrowed_inputs;
#[path = "constructor_generics/bounds_and_defaults.rs"]
mod bounds_and_defaults;
#[path = "constructor_generics/evaluation_order.rs"]
mod evaluation_order;
#[path = "constructor_generics/output_contracts.rs"]
mod output_contracts;
#[path = "constructor_generics/owned_results.rs"]
mod owned_results;
#[path = "constructor_generics/owner_and_callable_types.rs"]
mod owner_and_callable_types;
