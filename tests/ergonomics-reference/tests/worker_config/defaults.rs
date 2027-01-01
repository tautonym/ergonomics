use ergonomics_reference::worker_config::WorkerConfig;
use std::time::Duration;

#[test]
fn builder_and_default_reuse_the_same_declared_field_defaults() {
    let defaults = WorkerConfig::default();
    let built = WorkerConfig::builder().name("worker").build();
    assert_eq!(defaults, built);
    assert_eq!(defaults.batch_size(), 64);
    assert_eq!(defaults.buffer_limit(), 256);
    assert_eq!(defaults.retry_delay(), Duration::from_millis(250));
    assert_eq!(defaults.validate(), Ok(()));
}

#[test]
fn explicit_builder_values_override_shared_defaults() {
    let config = WorkerConfig::builder()
        .name("priority")
        .batch_size(8)
        .buffer_limit(16)
        .retry_delay(Duration::from_secs(1))
        .build()
        .checked()
        .unwrap();
    assert_eq!(config.name(), "priority");
    assert_eq!(config.batch_size(), 8);
    assert_eq!(config.buffer_limit(), 16);
    assert_eq!(config.retry_delay(), Duration::from_secs(1));
}

#[test]
fn checking_a_built_value_preserves_the_owned_name_allocation() {
    let name = String::from(" billing ");
    let original = name.as_ptr();
    let config = WorkerConfig::builder().name(name).build();
    assert_eq!(config.name().as_ptr(), original);
    let config = config.checked().unwrap();
    assert_eq!(config.name(), " billing ");
    assert_eq!(config.name().as_ptr(), original);
}
