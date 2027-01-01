use super::{cloned, NamedTrace, Trace};
use std::cell::RefCell;
use std::rc::Rc;

#[derive(ergonomics::Clone)]
struct TupleTrace(Trace, Trace);

#[test]
fn named_fields_clone_once_in_declaration_order() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let value = NamedTrace {
        first: Trace::new("first", &log),
        second: Trace::new("second", &log),
        third: Trace::new("third", &log),
    };
    let another = cloned(&value);
    assert_eq!(
        &*log.borrow(),
        &[("clone", "first"), ("clone", "second"), ("clone", "third")]
    );
    assert_eq!(another.first.name, "first");
    assert_eq!(another.second.name, "second");
    assert_eq!(another.third.name, "third");
}

#[test]
fn tuple_fields_clone_once_in_declaration_order() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let value = TupleTrace(Trace::new("left", &log), Trace::new("right", &log));
    let another = cloned(&value);
    assert_eq!(&*log.borrow(), &[("clone", "left"), ("clone", "right")]);
    assert_eq!(another.0.name, "left");
    assert_eq!(another.1.name, "right");
}

#[derive(ergonomics::Clone)]
enum Event<T> {
    Idle,
    Pair(T, T),
    Named { first: T, second: T },
    EmptyTuple(),
    EmptyNamed {},
}

#[test]
fn enums_preserve_variants_and_clone_only_the_active_payload_in_order() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let event = Event::Named {
        first: Trace::new("one", &log),
        second: Trace::new("two", &log),
    };
    let another = cloned(&event);
    let Event::Named { first, second } = &another else {
        panic!("the named variant must be preserved");
    };
    assert_eq!(first.name, "one");
    assert_eq!(second.name, "two");
    assert_eq!(&*log.borrow(), &[("clone", "one"), ("clone", "two")]);

    log.borrow_mut().clear();
    let pair = Event::Pair(Trace::new("three", &log), Trace::new("four", &log));
    let another_pair = cloned(&pair);
    let Event::Pair(first, second) = &another_pair else {
        panic!("the tuple variant must be preserved");
    };
    assert_eq!(first.name, "three");
    assert_eq!(second.name, "four");
    assert_eq!(&*log.borrow(), &[("clone", "three"), ("clone", "four")]);

    log.borrow_mut().clear();
    assert!(matches!(cloned(&Event::<Trace>::Idle), Event::Idle));
    assert!(matches!(
        cloned(&Event::<Trace>::EmptyTuple()),
        Event::EmptyTuple()
    ));
    assert!(matches!(
        cloned(&Event::<Trace>::EmptyNamed {}),
        Event::EmptyNamed {}
    ));
    assert!(log.borrow().is_empty());
}
