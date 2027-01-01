use ergonomics::Value;
use std::cell::Cell;
use std::rc::Rc;

#[derive(Value)]
#[value(from, as_ref, into_inner)]
struct Raw<T: ?Sized>(T);

struct MoveOnly {
    bytes: Box<[u8]>,
    calls: Rc<Cell<usize>>,
    drops: Rc<Cell<usize>>,
}

impl Drop for MoveOnly {
    fn drop(&mut self) {
        self.drops.set(self.drops.get() + 1);
    }
}

fn tracked(bytes: &[u8]) -> MoveOnly {
    MoveOnly {
        bytes: bytes.into(),
        calls: Rc::new(Cell::new(0)),
        drops: Rc::new(Cell::new(0)),
    }
}

#[path = "value/composition.rs"]
mod composition;
#[path = "value/construction.rs"]
mod construction;
#[path = "value/drop_and_visibility.rs"]
mod drop_and_visibility;
#[path = "value/generics.rs"]
mod generics;
#[path = "value/parsing.rs"]
mod parsing;
#[path = "value/views.rs"]
mod views;
