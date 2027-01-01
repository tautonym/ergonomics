use super::{events, record, reset_events, FAIL_THIRD};
use std::cell::Cell;

struct Tracked(&'static str);

impl Drop for Tracked {
    fn drop(&mut self) {
        record("drop", self.0);
    }
}

fn tracked(name: &'static str) -> Tracked {
    record("make", name);
    Tracked(name)
}

struct Implicit(Tracked);

impl Default for Implicit {
    fn default() -> Self {
        Self(tracked("second"))
    }
}

fn third() -> Tracked {
    if FAIL_THIRD.with(Cell::get) {
        record("panic", "third");
        panic!("third initialization failed");
    }
    tracked("third")
}

#[derive(ergonomics::Default)]
struct Sequence {
    #[default(tracked("first"))]
    first: Tracked,
    second: Implicit,
    #[default(third())]
    third: Tracked,
    #[default(tracked("fourth"))]
    fourth: Tracked,
}

#[test]
fn each_call_evaluates_reached_fields_once_in_order_without_cloning_or_caching() {
    reset_events();
    let first = Sequence::default();
    let second = Sequence::default();
    assert_eq!(first.first.0, "first");
    assert_eq!(first.second.0 .0, "second");
    assert_eq!(second.third.0, "third");
    assert_eq!(second.fourth.0, "fourth");
    assert_eq!(
        events(),
        [
            ("make", "first"),
            ("make", "second"),
            ("make", "third"),
            ("make", "fourth"),
            ("make", "first"),
            ("make", "second"),
            ("make", "third"),
            ("make", "fourth"),
        ]
    );
    drop((first, second));
    assert_eq!(
        events()
            .iter()
            .filter(|(operation, _)| *operation == "drop")
            .count(),
        8
    );
}

#[test]
fn a_panicking_initializer_drops_earlier_values_and_stops_later_work() {
    reset_events();
    FAIL_THIRD.with(|failure| failure.set(true));
    let result = std::panic::catch_unwind(Sequence::default);
    FAIL_THIRD.with(|failure| failure.set(false));
    assert!(result.is_err());
    let observed = events();
    assert_eq!(
        &observed[..3],
        &[("make", "first"), ("make", "second"), ("panic", "third")]
    );
    let mut dropped: Vec<_> = observed
        .iter()
        .filter_map(|(operation, name)| (*operation == "drop").then_some(*name))
        .collect();
    dropped.sort();
    assert_eq!(dropped, ["first", "second"]);
    assert_eq!(observed.len(), 5);
}
