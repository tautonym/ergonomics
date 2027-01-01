use super::{hash_writes, named, Probe, RecordingHasher};
use std::cell::RefCell;
use std::hash::{Hash, Hasher};
use std::rc::Rc;

#[test]
fn named_fields_compare_once_in_declaration_order() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let left = named([1, 2, 3], &log);
    let right = named([1, 2, 3], &log);

    assert!(left == right);
    assert_eq!(
        &*log.borrow(),
        &[("eq", "first"), ("eq", "second"), ("eq", "third")]
    );
}

#[test]
fn comparison_stops_at_the_first_unequal_field() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut left = named([1, 2, 3], &log);
    let right = named([9, 2, 3], &log);
    left.second.panic_on_eq = true;
    left.third.panic_on_eq = true;

    assert!(left != right);
    assert_eq!(&*log.borrow(), &[("eq", "first")]);
}

#[test]
fn default_ne_negates_the_owner_eq_without_calling_field_ne() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let left = named([1, 2, 3], &log);
    let right = named([1, 9, 3], &log);

    assert!(PartialEq::ne(&left, &right));
    assert_eq!(&*log.borrow(), &[("eq", "first"), ("eq", "second")]);
}

#[derive(ergonomics::PartialEq, ergonomics::Eq, ergonomics::Hash)]
struct Tuple(Probe, Probe);

#[test]
fn tuple_comparison_and_hashing_follow_field_order() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let left = Tuple(Probe::new("left", 5, &log), Probe::new("right", 8, &log));
    let right = Tuple(Probe::new("left", 5, &log), Probe::new("right", 8, &log));
    assert!(left == right);
    assert_eq!(&*log.borrow(), &[("eq", "left"), ("eq", "right")]);

    log.borrow_mut().clear();
    let actual = hash_writes(&left);
    assert_eq!(&*log.borrow(), &[("hash", "left"), ("hash", "right")]);
    let mut expected = RecordingHasher::default();
    Hash::hash(&5_u8, &mut expected);
    Hash::hash(&8_u8, &mut expected);
    assert_eq!(actual, expected.writes);
}

#[test]
fn named_hashing_calls_each_field_once_using_the_existing_hasher() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let value = named([1, 2, 3], &log);
    let mut state = RecordingHasher::default();
    state.write(b"caller prefix");
    Hash::hash(&value, &mut state);

    assert_eq!(
        &*log.borrow(),
        &[("hash", "first"), ("hash", "second"), ("hash", "third")]
    );
    assert_eq!(
        state.writes,
        [b"caller prefix".to_vec(), vec![1], vec![2], vec![3]]
    );
}

#[test]
fn hashing_panics_leave_prior_hasher_writes_and_skip_later_fields() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut value = named([1, 2, 3], &log);
    value.second.panic_on_hash = true;
    let mut state = RecordingHasher::default();

    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        Hash::hash(&value, &mut state);
    }));
    assert!(result.is_err());
    assert_eq!(&*log.borrow(), &[("hash", "first"), ("hash", "second")]);
    assert_eq!(state.writes, [vec![1], vec![2]]);
    assert_eq!(value.third.value, 3);
}

#[test]
fn comparison_panics_propagate_without_evaluating_later_fields() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut left = named([1, 2, 3], &log);
    let right = named([1, 2, 3], &log);
    left.second.panic_on_eq = true;

    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| left == right));
    assert!(result.is_err());
    assert_eq!(&*log.borrow(), &[("eq", "first"), ("eq", "second")]);
    assert_eq!(left.first.value, 1);
    assert_eq!(right.third.value, 3);
}
