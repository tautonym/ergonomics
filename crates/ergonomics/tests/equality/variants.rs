use super::{hash_writes, Probe, RecordingHasher};
use std::cell::RefCell;
use std::hash::Hash;
use std::rc::Rc;

#[derive(ergonomics::PartialEq, ergonomics::Eq, ergonomics::Hash)]
enum Event<T> {
    Ready,
    Pair(T, T),
    Named { first: T, second: T },
    EmptyTuple(),
    EmptyNamed {},
}

#[test]
fn different_enum_variants_do_not_compare_payloads() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut first = Probe::new("first", 1, &log);
    first.panic_on_eq = true;
    let left = Event::Pair(first, Probe::new("second", 2, &log));
    let right = Event::Named {
        first: Probe::new("first", 1, &log),
        second: Probe::new("second", 2, &log),
    };

    assert!(left != right);
    assert!(log.borrow().is_empty());
}

#[test]
fn matching_enum_payloads_use_field_comparison_in_declaration_order() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let left = Event::Named {
        first: Probe::new("first", 1, &log),
        second: Probe::new("second", 2, &log),
    };
    let right = Event::Named {
        first: Probe::new("first", 1, &log),
        second: Probe::new("second", 9, &log),
    };

    assert!(left != right);
    assert_eq!(&*log.borrow(), &[("eq", "first"), ("eq", "second")]);
}

#[test]
fn enum_hashing_writes_the_standard_discriminant_then_the_active_payload() {
    let cases = [
        Event::Ready,
        Event::Pair(3_u8, 5_u8),
        Event::Named {
            first: 8,
            second: 13,
        },
        Event::EmptyTuple(),
        Event::EmptyNamed {},
    ];
    for (left_index, value) in cases.iter().enumerate() {
        for (right_index, other) in cases.iter().enumerate() {
            assert_eq!(value == other, left_index == right_index);
        }
        let mut expected = RecordingHasher::default();
        Hash::hash(&std::mem::discriminant(value), &mut expected);
        match value {
            Event::Pair(first, second) | Event::Named { first, second } => {
                Hash::hash(first, &mut expected);
                Hash::hash(second, &mut expected);
            }
            Event::Ready | Event::EmptyTuple() | Event::EmptyNamed {} => {}
        }
        assert_eq!(hash_writes(value), expected.writes);
    }
}

#[derive(ergonomics::PartialEq, ergonomics::Eq, ergonomics::Hash)]
#[repr(i16)]
enum WireCode {
    Negative = -17,
    Small = 3,
    Large = 900,
}

#[test]
fn explicit_enum_discriminants_are_forwarded_without_a_hash_layout_assumption() {
    for code in [WireCode::Negative, WireCode::Small, WireCode::Large] {
        let expected = hash_writes(&std::mem::discriminant(&code));
        assert_eq!(hash_writes(&code), expected);
    }
    assert!(WireCode::Negative != WireCode::Small);
}
