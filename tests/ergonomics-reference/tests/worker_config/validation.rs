use ergonomics_reference::worker_config::{ConfigError, WorkerConfig};
use std::time::Duration;

#[test]
fn field_checks_stop_at_the_first_declared_failure() {
    let invalid = WorkerConfig::builder()
        .name("")
        .batch_size(0)
        .buffer_limit(0)
        .retry_delay(Duration::ZERO)
        .build();
    assert_eq!(invalid.validate(), Err(ConfigError::EmptyName));

    let invalid = WorkerConfig::builder()
        .name("jobs")
        .batch_size(0)
        .buffer_limit(0)
        .build();
    assert_eq!(invalid.validate(), Err(ConfigError::BatchSize));
    let invalid = WorkerConfig::builder().name("jobs").buffer_limit(0).build();
    assert_eq!(invalid.validate(), Err(ConfigError::BufferLimit));
}

#[test]
fn record_checks_follow_all_field_checks() {
    let invalid = WorkerConfig::builder()
        .name("jobs")
        .batch_size(512)
        .retry_delay(Duration::ZERO)
        .build();
    assert_eq!(invalid.validate(), Err(ConfigError::RetryDelay));
    let invalid = WorkerConfig::builder().name("jobs").batch_size(512).build();
    assert_eq!(invalid.validate(), Err(ConfigError::BatchExceedsBuffer));
}

#[test]
fn building_a_candidate_and_accepting_it_are_explicit_operations() {
    let candidate = WorkerConfig::builder().name("jobs").batch_size(0).build();
    assert_eq!(candidate.batch_size(), 0);
    assert_eq!(candidate.checked().unwrap_err(), ConfigError::BatchSize);
}

#[test]
fn retry_delay_accepts_its_boundary_and_rejects_values_above_it() {
    let accepted = WorkerConfig::builder()
        .name("jobs")
        .retry_delay(Duration::from_secs(60))
        .build();
    assert_eq!(accepted.validate(), Ok(()));
    let rejected = WorkerConfig::builder()
        .name("jobs")
        .retry_delay(Duration::from_secs(61))
        .build();
    assert_eq!(rejected.validate(), Err(ConfigError::RetryDelay));
}
