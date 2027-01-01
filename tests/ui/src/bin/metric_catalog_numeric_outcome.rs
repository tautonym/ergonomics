use ergonomics_reference::metric_catalog::SqlMetrics;

fn main() {
    let mut metrics = SqlMetrics::default();
    metrics.record_acquire(1u8);
}
