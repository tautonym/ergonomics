use std::cell::{Cell, RefCell};

struct NoDefault(u16);

trait Schema {
    type Item;
}

struct TextSchema;

impl Schema for TextSchema {
    type Item = String;
}

thread_local! {
    static EVENTS: RefCell<Vec<(&'static str, &'static str)>> = const { RefCell::new(Vec::new()) };
    static FAIL_THIRD: Cell<bool> = const { Cell::new(false) };
}

fn record(operation: &'static str, name: &'static str) {
    EVENTS.with(|events| events.borrow_mut().push((operation, name)));
}

fn reset_events() {
    EVENTS.with(|events| events.borrow_mut().clear());
    FAIL_THIRD.with(|failure| failure.set(false));
}

fn events() -> Vec<(&'static str, &'static str)> {
    EVENTS.with(|events| events.borrow().clone())
}

#[path = "defaults/bounds.rs"]
mod bounds;
#[path = "defaults/builders.rs"]
mod builders;
#[path = "defaults/evaluation_order.rs"]
mod evaluation_order;
#[path = "defaults/expressions_and_hygiene.rs"]
mod expressions_and_hygiene;
#[path = "defaults/structs.rs"]
mod structs;
#[path = "defaults/variants.rs"]
mod variants;
