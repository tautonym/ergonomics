use ergonomics_reference::consumer::{DeadLetter, Offset, Topic};
use ergonomics_reference::opaque_queries::{failures_from, DeadLetterQueryExt};

use super::support::{offsets, records, report};

#[test]
fn inclusive_cutoff_preserves_terminal_processing_order() {
    let topic: Topic = "audit.events".parse().unwrap();
    let records = records();
    let report = report(&topic, &records);

    assert_eq!(offsets(report.failures_from(42.into())), [42, 43]);
    assert_eq!(offsets(report.failures_from(0.into())), [41, 42, 43]);
    assert_eq!(offsets(report.failures_from(43.into())), [43]);
    assert!(report.failures_from(44.into()).next().is_none());
    assert!(report.failures_from(u64::MAX.into()).next().is_none());
}

#[test]
fn direct_and_generated_calls_yield_the_same_entries() {
    let topic: Topic = "audit.events".parse().unwrap();
    let records = records();
    let report = report(&topic, &records);
    let direct: Vec<_> = failures_from(&report, Offset::from(41)).collect();
    let generated: Vec<_> = report.failures_from(41.into()).collect();

    assert_eq!(direct.len(), generated.len());
    for (left, right) in direct.into_iter().zip(generated) {
        assert!(std::ptr::eq(left, right));
    }
}

#[test]
fn classification_uses_the_decision_kind_even_when_reasons_match() {
    let topic: Topic = "audit.events".parse().unwrap();
    let records = records();
    let report = report(&topic, &records);
    let failures = report.dead_letters();

    assert!(failures
        .iter()
        .all(|failure| failure.reason() == "same reason"));
    assert_eq!(offsets(failures.exhausted_retries()), [42]);
    assert_eq!(offsets(failures.explicit_rejections()), [41, 43]);
}

#[test]
fn front_and_back_consumption_do_not_duplicate_or_skip_matches() {
    let topic: Topic = "audit.events".parse().unwrap();
    let records = records();
    let report = report(&topic, &records);
    let mut selected = report.failures_from(40.into());

    assert_eq!(selected.next().unwrap().delivery().offset(), 41.into());
    assert_eq!(selected.next_back().unwrap().delivery().offset(), 43.into());
    assert_eq!(selected.next_back().unwrap().delivery().offset(), 42.into());
    assert!(selected.next().is_none());
}

#[test]
fn extension_results_support_reverse_iteration_through_a_generic_contract() {
    fn reverse_rejections<'view, 'payload, T>(value: &'view T) -> Vec<u64>
    where
        'payload: 'view,
        T: DeadLetterQueryExt<'payload> + ?Sized,
    {
        offsets(value.explicit_rejections().rev())
    }

    let topic: Topic = "audit.events".parse().unwrap();
    let records = records();
    let report = report(&topic, &records);

    assert_eq!(reverse_rejections(report.dead_letters()), [43, 41]);
    assert_eq!(
        offsets(report.dead_letters().exhausted_retries().rev()),
        [42]
    );
}

#[test]
fn trait_qualified_calls_and_empty_foreign_slices_are_ordinary_rust() {
    let empty: &[DeadLetter<'_>] = &[];
    assert!(DeadLetterQueryExt::exhausted_retries(empty)
        .next()
        .is_none());
    assert!(DeadLetterQueryExt::explicit_rejections(empty)
        .next()
        .is_none());

    let topic: Topic = "audit.events".parse().unwrap();
    let records = records();
    let report = report(&topic, &records);
    assert_eq!(
        offsets(DeadLetterQueryExt::explicit_rejections(
            report.dead_letters()
        )),
        [41, 43],
    );
}
