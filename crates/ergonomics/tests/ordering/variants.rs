use super::Probe;
use std::cell::RefCell;
use std::cmp::Ordering;
use std::rc::Rc;

#[derive(ergonomics::PartialEq, ergonomics::Eq, ergonomics::PartialOrd, ergonomics::Ord)]
enum Event<T> {
    Ready,
    Pair(T, T),
    Named { first: T, second: T },
    EmptyTuple(),
    EmptyNamed {},
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum StandardEvent<T> {
    Ready,
    Pair(T, T),
    Named { first: T, second: T },
    EmptyTuple(),
    EmptyNamed {},
}

#[test]
fn implicit_enum_order_matches_the_builtin_derive_for_every_shape() {
    let actual = [
        Event::Ready,
        Event::Pair(2, 9),
        Event::Pair(3, 0),
        Event::Named {
            first: 1,
            second: 2,
        },
        Event::Named {
            first: 1,
            second: 3,
        },
        Event::EmptyTuple(),
        Event::EmptyNamed {},
    ];
    let expected = [
        StandardEvent::Ready,
        StandardEvent::Pair(2, 9),
        StandardEvent::Pair(3, 0),
        StandardEvent::Named {
            first: 1,
            second: 2,
        },
        StandardEvent::Named {
            first: 1,
            second: 3,
        },
        StandardEvent::EmptyTuple(),
        StandardEvent::EmptyNamed {},
    ];
    for (i, left) in actual.iter().enumerate() {
        for (j, right) in actual.iter().enumerate() {
            assert_eq!(left.cmp(right), expected[i].cmp(&expected[j]));
            assert_eq!(
                left.partial_cmp(right),
                expected[i].partial_cmp(&expected[j])
            );
            assert_eq!(left.partial_cmp(right), Some(left.cmp(right)));
        }
    }
}

#[test]
fn same_enum_variant_compares_payloads_left_to_right() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let left = Event::Named {
        first: Probe::new("first", 2, &log),
        second: Probe::new("second", 5, &log),
    };
    let right = Event::Named {
        first: Probe::new("first", 2, &log),
        second: Probe::new("second", 8, &log),
    };
    assert_eq!(left.cmp(&right), Ordering::Less);
    assert_eq!(&*log.borrow(), &[("cmp", "first"), ("cmp", "second")]);
    log.borrow_mut().clear();
    assert_eq!(left.partial_cmp(&right), Some(Ordering::Less));
    assert_eq!(
        &*log.borrow(),
        &[("partial_cmp", "first"), ("partial_cmp", "second")]
    );
}

#[test]
fn different_enum_variants_do_not_compare_payloads() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut first = Probe::new("first", 99, &log);
    first.panic_on_compare = true;
    let left = Event::Pair(first, Probe::new("second", 99, &log));
    let right = Event::Named {
        first: Probe::new("first", 0, &log),
        second: Probe::new("second", 0, &log),
    };
    assert_eq!(left.cmp(&right), Ordering::Less);
    assert_eq!(left.partial_cmp(&right), Some(Ordering::Less));
    assert!(log.borrow().is_empty());
}

#[derive(ergonomics::PartialEq, ergonomics::PartialOrd)]
enum PartialEvent {
    Sample(f64, f64),
    Ready,
}

#[test]
fn enum_variant_identity_precedes_incomparable_payloads() {
    let sample = PartialEvent::Sample(f64::NAN, 5.0);
    assert_eq!(sample.partial_cmp(&PartialEvent::Sample(1.0, 0.0)), None);
    assert_eq!(
        sample.partial_cmp(&PartialEvent::Ready),
        Some(Ordering::Less)
    );
    assert_eq!(
        PartialEvent::Ready.partial_cmp(&sample),
        Some(Ordering::Greater)
    );
}
