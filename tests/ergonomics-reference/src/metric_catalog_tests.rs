use super::{AcquireOutcome, OperationOutcome, SqlMetrics};

#[test]
fn saturated_counters_do_not_wrap_or_affect_other_slots() {
    let mut metrics = SqlMetrics::default();
    metrics.acquisitions[AcquireOutcome::Timeout.index()] = u64::MAX;
    metrics.operations[OperationOutcome::Rejected.index()] = u64::MAX;

    metrics.record_acquire(AcquireOutcome::Timeout);
    metrics.record_operation(OperationOutcome::Rejected);

    assert_eq!(metrics.acquire_count(&AcquireOutcome::Timeout), u64::MAX);
    assert_eq!(
        metrics.operation_count(&OperationOutcome::Rejected),
        u64::MAX
    );
    assert_eq!(metrics.acquire_count(&AcquireOutcome::Acquired), 0);
    assert_eq!(metrics.operation_count(&OperationOutcome::Committed), 0);
}
