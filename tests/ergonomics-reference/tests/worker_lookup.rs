use std::time::Duration;

use ergonomics_reference::worker_config::{
    ConfigError, ConfigReadError, WorkerConfig, WorkerConfigPatch,
};

fn configured() -> WorkerConfig {
    WorkerConfig::builder()
        .name("billing")
        .batch_size(32)
        .buffer_limit(128)
        .build()
        .checked()
        .unwrap()
}

#[test]
fn missing_keys_preserve_the_existing_configuration() {
    let original = configured();
    let allocation = original.name().as_ptr();
    let patch = WorkerConfigPatch::try_from_lookup(|_| Ok(None::<&str>)).unwrap();
    assert!(patch.is_empty());
    let accepted = patch.try_apply(original).unwrap();
    assert_eq!(accepted.name().as_ptr(), allocation);
    assert_eq!(accepted.batch_size(), 32);
    assert_eq!(accepted.buffer_limit(), 128);
    assert_eq!(accepted.retry_delay(), Duration::from_millis(250));
}

#[test]
fn owned_source_values_are_parsed_before_checked_application() {
    let mut keys = Vec::new();
    let patch = WorkerConfigPatch::try_from_lookup(|key| {
        keys.push(key);
        Ok(match key {
            "WORKER_NAME" => Some(String::from("notifications")),
            "WORKER_BATCH" => Some(String::from("96")),
            "WORKER_BUFFER" => Some(String::from("256")),
            "WORKER_RETRY_MS" => Some(String::from("500")),
            _ => unreachable!(),
        })
    })
    .unwrap();
    assert_eq!(
        keys,
        [
            "WORKER_NAME",
            "WORKER_BATCH",
            "WORKER_BUFFER",
            "WORKER_RETRY_MS"
        ]
    );
    let accepted = patch.try_apply(configured()).unwrap();
    assert_eq!(accepted.name(), "notifications");
    assert_eq!(accepted.batch_size(), 96);
    assert_eq!(accepted.buffer_limit(), 256);
    assert_eq!(accepted.retry_delay(), Duration::from_millis(500));
}

#[test]
fn first_parse_failure_names_the_key_without_exposing_the_value() {
    let original = configured();
    let allocation = original.name().as_ptr();
    let raw = "private-invalid-value";
    let mut keys = Vec::new();
    let error = WorkerConfigPatch::try_from_lookup(|key| {
        keys.push(key);
        Ok((key == "WORKER_BATCH").then_some(raw))
    })
    .err()
    .unwrap();
    assert_eq!(keys, ["WORKER_NAME", "WORKER_BATCH"]);
    assert_eq!(
        error,
        ConfigReadError::InvalidValue {
            key: "WORKER_BATCH",
            expected: "a nonnegative integer",
        }
    );
    assert!(!format!("{error:?}").contains(raw));
    assert!(!error.to_string().contains(raw));
    assert_eq!(original.name().as_ptr(), allocation);
    assert_eq!(original.batch_size(), 32);
}

#[test]
fn source_failure_is_separate_from_validation_failure() {
    let error = WorkerConfigPatch::try_from_lookup(|key| {
        Err::<Option<String>, _>(ConfigReadError::NonUnicode { key })
    })
    .err()
    .unwrap();
    assert_eq!(error, ConfigReadError::NonUnicode { key: "WORKER_NAME" });
}

#[test]
fn parsed_cross_field_failure_recovers_changes_for_correction() {
    let original = configured();
    let allocation = original.name().as_ptr();
    let patch =
        WorkerConfigPatch::try_from_lookup(|key| Ok((key == "WORKER_BATCH").then_some("512")))
            .unwrap();
    let rejected = patch.try_apply(original).unwrap_err();
    assert_eq!(rejected.error(), &ConfigError::BatchExceedsBuffer);
    let (original, requested, _) = rejected.into_parts();
    assert_eq!(original.name().as_ptr(), allocation);
    assert_eq!(original.batch_size(), 32);
    let accepted = requested.buffer_limit(1_024).try_apply(original).unwrap();
    assert_eq!(accepted.name().as_ptr(), allocation);
    assert_eq!(accepted.batch_size(), 512);
    assert_eq!(accepted.buffer_limit(), 1_024);
}

#[test]
fn empty_text_and_out_of_range_values_reach_authored_validation() {
    let patch =
        WorkerConfigPatch::try_from_lookup(|key| Ok((key == "WORKER_NAME").then_some(""))).unwrap();
    assert_eq!(
        patch.try_apply(configured()).unwrap_err().error(),
        &ConfigError::EmptyName
    );

    let patch =
        WorkerConfigPatch::try_from_lookup(|key| Ok((key == "WORKER_RETRY_MS").then_some("60001")))
            .unwrap();
    assert_eq!(
        patch.try_apply(configured()).unwrap_err().error(),
        &ConfigError::RetryDelay
    );
}
