#![deny(warnings)]
#![forbid(unsafe_code)]

use ergonomics_reference::metric_catalog::{AcquireOutcome, OperationOutcome, SqlMetrics};

#[test]
fn zeroed_metrics_publish_every_canonical_label_in_order() {
    let metrics = SqlMetrics::default();
    assert_eq!(metrics.acquire_samples().len(), AcquireOutcome::COUNT);
    assert_eq!(metrics.operation_samples().len(), OperationOutcome::COUNT);
    assert_eq!(
        metrics.acquire_samples().collect::<Vec<_>>(),
        [("acquired", 0), ("timeout", 0), ("closed", 0)]
    );
    assert_eq!(
        metrics.operation_samples().collect::<Vec<_>>(),
        [("committed", 0), ("rejected", 0), ("timeout", 0)]
    );
}

#[test]
fn typed_outcomes_keep_stages_and_slots_independent() {
    let mut metrics = SqlMetrics::default();
    metrics.record_acquire(AcquireOutcome::Acquired);
    metrics.record_acquire(AcquireOutcome::Acquired);
    metrics.record_acquire(AcquireOutcome::Timeout);
    metrics.record_operation(OperationOutcome::Committed);
    metrics.record_operation(OperationOutcome::Rejected);
    metrics.record_operation(OperationOutcome::Timeout);
    metrics.record_operation(OperationOutcome::Timeout);

    assert_eq!(metrics.acquire_count(&AcquireOutcome::Acquired), 2);
    assert_eq!(metrics.acquire_count(&AcquireOutcome::Timeout), 1);
    assert_eq!(metrics.acquire_count(&AcquireOutcome::Closed), 0);
    assert_eq!(metrics.operation_count(&OperationOutcome::Timeout), 2);
    assert_eq!(
        metrics.operation_samples().collect::<Vec<_>>(),
        [("committed", 1), ("rejected", 1), ("timeout", 2)]
    );
}

#[test]
fn accepted_aliases_record_into_existing_canonical_slots() {
    let mut metrics = SqlMetrics::default();
    metrics.record_acquire(AcquireOutcome::parse_code("ready").unwrap());
    metrics.record_operation(OperationOutcome::parse_code("ok").unwrap());
    assert_eq!(AcquireOutcome::CODES, ["acquired", "timeout", "closed"]);
    assert_eq!(
        OperationOutcome::CODES,
        ["committed", "rejected", "timeout"]
    );
    assert_eq!(metrics.acquire_samples().next(), Some(("acquired", 1)));
    assert_eq!(metrics.operation_samples().next(), Some(("committed", 1)));
    assert!(AcquireOutcome::parse_code("unexpected").is_none());
    assert!(OperationOutcome::from_index(OperationOutcome::COUNT).is_none());
}

#[test]
fn catalog_iteration_and_reverse_lookup_agree_with_metric_storage() {
    let mut metrics = SqlMetrics::default();
    for outcome in AcquireOutcome::ALL {
        metrics.record_acquire(outcome);
    }
    for index in 0..OperationOutcome::COUNT {
        metrics.record_operation(OperationOutcome::from_index(index).unwrap());
    }
    for outcome in AcquireOutcome::ALL {
        assert_eq!(metrics.acquire_count(&outcome), 1);
    }
    for outcome in OperationOutcome::ALL {
        assert_eq!(metrics.operation_count(&outcome), 1);
    }
}
