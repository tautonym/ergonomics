use ergonomics_reference::metric_catalog::{AcquireOutcome, OperationOutcome, SqlMetrics};

fn main() {
    let mut metrics = SqlMetrics::default();
    metrics.record_acquire(AcquireOutcome::Acquired);
    metrics.record_acquire(AcquireOutcome::Acquired);
    metrics.record_acquire(AcquireOutcome::Timeout);
    metrics.record_operation(OperationOutcome::Committed);
    metrics.record_operation(OperationOutcome::Timeout);

    for (outcome, count) in metrics.acquire_samples() {
        println!("sql_acquire_total{{outcome=\"{outcome}\"}} {count}");
    }
    for (outcome, count) in metrics.operation_samples() {
        println!("sql_operation_total{{outcome=\"{outcome}\"}} {count}");
    }
}
