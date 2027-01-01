use super::{cloned, copied, NamedTrace, Trace};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

thread_local! {
    static COPY_FIELD_CLONES: Cell<usize> = const { Cell::new(0) };
}

#[derive(Copy)]
struct CopyField(u8);

// Returning the same value preserves the Copy contract; the counter makes
// an explicit field clone distinguishable from an implicit copy. The policy
// belongs on the impl, where newer Clippy versions emit this diagnostic.
#[allow(clippy::non_canonical_clone_impl)]
impl Clone for CopyField {
    fn clone(&self) -> Self {
        COPY_FIELD_CLONES.with(|calls| calls.set(calls.get() + 1));
        *self
    }
}

#[derive(ergonomics::Clone, ergonomics::Copy)]
struct CopyRecord(CopyField);

#[test]
fn an_explicit_clone_calls_field_clone_even_when_the_owner_is_copy() {
    COPY_FIELD_CLONES.with(|calls| calls.set(0));
    let original = CopyRecord(CopyField(11));
    let (first, second) = copied(original);
    assert_eq!(COPY_FIELD_CLONES.with(Cell::get), 0);

    let another = cloned(&original);
    assert_eq!(COPY_FIELD_CLONES.with(Cell::get), 1);
    assert_eq!(first.0 .0, 11);
    assert_eq!(second.0 .0, 11);
    assert_eq!(another.0 .0, 11);
}

#[derive(ergonomics::Clone)]
struct Destination(Trace);

#[test]
fn default_clone_from_clones_then_replaces_without_calling_field_clone_from() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut destination = Destination(Trace::new("old", &log));
    let source = Destination(Trace::new("new", &log));
    destination.clone_from(&source);

    assert_eq!(destination.0.name, "new");
    assert_eq!(&*log.borrow(), &[("clone", "new"), ("drop", "old")]);
}

#[test]
fn a_clone_panic_drops_completed_clones_and_keeps_the_source_alive() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut failing = Trace::new("second", &log);
    failing.panic_on_clone = true;
    let value = NamedTrace {
        first: Trace::new("first", &log),
        second: failing,
        third: Trace::new("third", &log),
    };

    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| cloned(&value)));
    assert!(result.is_err());
    assert_eq!(
        &*log.borrow(),
        &[("clone", "first"), ("clone", "second"), ("drop", "first")]
    );
    assert_eq!(value.first.name, "first");
    assert_eq!(value.second.name, "second");
    assert_eq!(value.third.name, "third");

    log.borrow_mut().clear();
    drop(value);
    assert_eq!(
        &*log.borrow(),
        &[("drop", "first"), ("drop", "second"), ("drop", "third")]
    );
}

#[derive(ergonomics::Clone)]
struct DropOwner {
    drops: Rc<Cell<usize>>,
}

impl Drop for DropOwner {
    fn drop(&mut self) {
        self.drops.set(self.drops.get() + 1);
    }
}

#[test]
fn a_drop_owner_clones_and_drops_normally() {
    let drops = Rc::new(Cell::new(0));
    let original = DropOwner {
        drops: Rc::clone(&drops),
    };
    let another = cloned(&original);
    assert_eq!(drops.get(), 0);
    drop(original);
    assert_eq!(drops.get(), 1);
    drop(another);
    assert_eq!(drops.get(), 2);
}
