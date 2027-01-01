//! Run with `cargo run -p ergonomics-reference --example component_groups`.

use ergonomics_reference::component_groups::{ComponentChecks, Metric, PoolMetrics};

fn main() {
    let metrics = PoolMetrics::new(8, 3, 5);
    assert_eq!(PoolMetrics::COLLECTOR_COUNT, 3);
    assert_eq!(metrics.collectors().map(Metric::sample), [8, 3, 5]);

    let storage = true;
    let queue = true;
    let checks = ComponentChecks::new(&storage, &queue);
    assert!(checks.is_ready());
}
