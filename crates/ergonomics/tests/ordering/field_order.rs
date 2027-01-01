use super::{named, Probe};
use std::cell::RefCell;
use std::cmp::Ordering;
use std::rc::Rc;

#[test]
fn named_fields_are_compared_once_in_declaration_order_without_equality_probes() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let left = named([1, 2, 3], &log);
    let right = named([1, 2, 3], &log);
    assert_eq!(left.partial_cmp(&right), Some(Ordering::Equal));
    assert_eq!(
        &*log.borrow(),
        &[
            ("partial_cmp", "first"),
            ("partial_cmp", "second"),
            ("partial_cmp", "third")
        ]
    );
    log.borrow_mut().clear();
    assert_eq!(left.cmp(&right), Ordering::Equal);
    assert_eq!(
        &*log.borrow(),
        &[("cmp", "first"), ("cmp", "second"), ("cmp", "third")]
    );
}

#[derive(ergonomics::PartialEq, ergonomics::Eq, ergonomics::PartialOrd, ergonomics::Ord)]
struct Pair(Probe, Probe);

#[test]
fn first_different_tuple_field_short_circuits_both_orders() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut later = Probe::new("later", 0, &log);
    later.panic_on_compare = true;
    let left = Pair(Probe::new("first", 3, &log), later);
    let right = Pair(Probe::new("first", 7, &log), Probe::new("later", 0, &log));
    assert_eq!(left.partial_cmp(&right), Some(Ordering::Less));
    assert_eq!(&*log.borrow(), &[("partial_cmp", "first")]);
    log.borrow_mut().clear();
    assert_eq!(right.cmp(&left), Ordering::Greater);
    assert_eq!(&*log.borrow(), &[("cmp", "first")]);
}

#[derive(ergonomics::PartialEq, ergonomics::PartialOrd)]
struct Measurement {
    first: f64,
    later: Probe,
}

#[test]
fn an_incomparable_field_returns_none_without_comparing_later_fields() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut later = Probe::new("later", 0, &log);
    later.panic_on_compare = true;
    let left = Measurement {
        first: f64::NAN,
        later,
    };
    let right = Measurement {
        first: 3.0,
        later: Probe::new("later", 100, &log),
    };
    assert_eq!(left.partial_cmp(&right), None);
    assert!(!PartialOrd::lt(&left, &right));
    assert!(!PartialOrd::le(&left, &right));
    assert!(!PartialOrd::gt(&left, &right));
    assert!(!PartialOrd::ge(&left, &right));
    assert!(log.borrow().is_empty());
}

#[derive(ergonomics::PartialEq, ergonomics::PartialOrd)]
struct Sample(f64, f64);

#[test]
fn partial_order_keeps_float_incomparability_and_stops_before_a_later_nan() {
    let cases = [
        (
            Sample(1.0, f64::NAN),
            Sample(2.0, 0.0),
            Some(Ordering::Less),
        ),
        (
            Sample(2.0, 0.0),
            Sample(1.0, f64::NAN),
            Some(Ordering::Greater),
        ),
        (Sample(1.0, f64::NAN), Sample(1.0, 0.0), None),
        (Sample(1.0, 2.0), Sample(1.0, 2.0), Some(Ordering::Equal)),
    ];
    for (left, right, expected) in cases {
        assert_eq!(left.partial_cmp(&right), expected);
    }
}

#[test]
fn the_standard_comparison_operators_use_the_derived_partial_cmp() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let left = named([1, 5, 9], &log);
    let right = named([2, 0, 0], &log);
    assert!(left < right);
    assert!(left <= right);
    assert!(right > left);
    assert!(right >= left);
    assert_eq!(&*log.borrow(), &[("partial_cmp", "first"); 4]);
}

#[test]
fn comparison_panics_propagate_without_evaluating_later_fields_or_consuming_values() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut left = named([1, 2, 3], &log);
    let right = named([1, 2, 3], &log);
    left.second.panic_on_compare = true;
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| left.cmp(&right)));
    assert!(result.is_err());
    assert_eq!(&*log.borrow(), &[("cmp", "first"), ("cmp", "second")]);
    log.borrow_mut().clear();
    let result =
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| left.partial_cmp(&right)));
    assert!(result.is_err());
    assert_eq!(
        &*log.borrow(),
        &[("partial_cmp", "first"), ("partial_cmp", "second")]
    );
    assert_eq!(left.third.value, 3);
    assert_eq!(right.third.value, 3);
}
