use std::cell::{Cell, RefCell};
use std::fmt::{self, Write};
use std::panic::{catch_unwind, AssertUnwindSafe};

pub struct Source<'a>(pub &'a RefCell<Vec<&'static str>>, pub bool);

struct View<'a>(&'a Source<'a>);

impl fmt::Debug for View<'_> {
    fn fmt(&self, _: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0 .0.borrow_mut().push("format");
        if self.0 .1 {
            panic!("summary view formatter panic");
        }
        Err(fmt::Error)
    }
}

impl Drop for View<'_> {
    fn drop(&mut self) {
        self.0 .0.borrow_mut().push("drop");
    }
}

fn view<'a>(source: &'a Source<'a>) -> View<'a> {
    source.0.borrow_mut().push("callback");
    View(source)
}

#[derive(ergonomics::Debug)]
pub struct Pair<'a>(
    #[debug(summary = view)] pub Source<'a>,
    #[debug(summary = view)] pub Source<'a>,
);

#[test]
fn view_formatter_errors_propagate_without_skipping_later_arguments() {
    let events = RefCell::new(Vec::new());
    let value = Pair(Source(&events, false), Source(&events, false));
    assert_eq!(write!(&mut String::new(), "{value:?}"), Err(fmt::Error));
    assert_eq!(
        *events.borrow(),
        ["callback", "format", "drop", "callback", "drop"]
    );
    assert!(core::ptr::eq(value.0 .0, value.1 .0));
    events.borrow_mut().clear();
    drop(view(&value.1));
    assert_eq!(*events.borrow(), ["callback", "drop"]);
}

#[test]
fn view_formatter_panics_drop_the_view_and_stop_later_callbacks() {
    let events = RefCell::new(Vec::new());
    let value = Pair(Source(&events, true), Source(&events, false));
    assert!(catch_unwind(AssertUnwindSafe(|| format!("{value:?}"))).is_err());
    assert_eq!(*events.borrow(), ["callback", "format", "drop"]);
}

fn outcome(_: &super::shapes::Opaque) -> Result<u8, &'static str> {
    Err("summary value")
}

#[derive(ergonomics::Debug)]
pub struct Outcome(#[debug(summary = outcome)] pub super::shapes::Opaque);

#[test]
fn result_is_an_ordinary_summary_value_not_a_validation_protocol() {
    let value = Outcome(super::shapes::Opaque);
    assert_eq!(format!("{value:?}"), "Outcome(Err(\"summary value\"))");
    assert_eq!(outcome(&value.0), Err("summary value"));
}

pub struct DropOnly<'a>(pub &'a Cell<usize>);

impl Drop for DropOnly<'_> {
    fn drop(&mut self) {
        self.0.set(self.0.get() + 1);
    }
}

#[derive(ergonomics::Debug)]
pub struct Hidden<'a>(#[debug(skip)] pub DropOnly<'a>);

#[test]
fn formatting_a_skipped_field_does_not_move_or_drop_it() {
    let drops = Cell::new(0);
    let value = Hidden(DropOnly(&drops));
    assert_eq!(format!("{value:?}"), "Hidden(..)");
    assert_eq!(drops.get(), 0);
    assert!(core::ptr::eq(value.0 .0, &drops));
    drop(value);
    assert_eq!(drops.get(), 1);
}
