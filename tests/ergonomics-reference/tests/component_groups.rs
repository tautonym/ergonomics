use ergonomics_reference::component_groups::{ComponentChecks, Metric, PoolMetrics};

#[test]
fn collector_membership_count_and_values_agree() {
    let metrics = PoolMetrics::new(8, 3, 5);
    let collectors = metrics.collectors();
    assert_eq!(collectors.len(), PoolMetrics::COLLECTOR_COUNT);
    assert_eq!(collectors.map(Metric::sample), [8, 3, 5]);
}

#[test]
fn health_groups_borrow_local_component_state() {
    let storage = true;
    let queue = false;
    let checks = ComponentChecks::new(&storage, &queue);
    assert_eq!(checks.checks().len(), ComponentChecks::CHECK_COUNT);
    assert!(!checks.is_ready());
    let ready = true;
    assert!(ComponentChecks::new(&storage, &ready).is_ready());
}
