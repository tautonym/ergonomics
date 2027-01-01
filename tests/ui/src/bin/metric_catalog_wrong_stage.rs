use ergonomics_reference::metric_catalog::{AcquireOutcome, SqlMetrics};

fn main() {
    let mut metrics = SqlMetrics::default();
    metrics.record_operation(AcquireOutcome::Timeout);
}
