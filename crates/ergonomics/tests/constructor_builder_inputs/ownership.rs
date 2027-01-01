use super::support::Tracked;
use std::cell::Cell;
use std::rc::Rc;

struct Stored<T>(T);

#[ergonomics::builder]
impl<T> Stored<T> {
    #[builder]
    fn new(value: impl Into<T>) -> Self {
        Self(value.into())
    }
}

fn send_sync<T: Send + Sync>(_: T) {}

#[test]
fn missing_inputs_do_not_claim_ownership_of_the_eventual_output() {
    send_sync(Stored::<Rc<u8>>::builder());
    send_sync(Stored::<String>::builder().value("stored"));
    let value = Rc::new(7_u8);
    let stored = Stored::builder().value(value.clone()).build();
    assert!(Rc::ptr_eq(&stored.0, &value));
}

struct Measured(usize);

#[ergonomics::builder]
impl Measured {
    #[builder]
    fn new(source: impl AsRef<str>) -> Self {
        Self(source.as_ref().len())
    }
}

#[test]
fn abandoned_anonymous_values_drop_once_without_calling_the_constructor() {
    let reads = Rc::new(Cell::new(0));
    let drops = Rc::new(Cell::new(0));
    drop(Measured::builder().source(Tracked {
        reads: reads.clone(),
        drops: drops.clone(),
    }));
    assert_eq!(reads.get(), 0);
    assert_eq!(drops.get(), 1);
}

#[test]
fn completed_anonymous_values_are_used_and_dropped_once() {
    let reads = Rc::new(Cell::new(0));
    let drops = Rc::new(Cell::new(0));
    let result = Measured::builder()
        .source(Tracked {
            reads: reads.clone(),
            drops: drops.clone(),
        })
        .build();
    assert_eq!(result.0, 7);
    assert_eq!(reads.get(), 1);
    assert_eq!(drops.get(), 1);
}
