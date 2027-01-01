use ergonomics_reference::worker_config::{ConfigError, WorkerConfig, WorkerConfigPatch};

#[test]
fn rejected_patch_preserves_both_names_and_can_be_corrected() {
    let original = WorkerConfig::builder().name("original").build();
    let original_allocation = original.name().as_ptr();
    let replacement = String::from("replacement");
    let replacement_allocation = replacement.as_ptr();
    let rejection = WorkerConfigPatch::new()
        .name(replacement)
        .batch_size(512)
        .try_apply(original)
        .unwrap_err();
    assert_eq!(*rejection.error(), ConfigError::BatchExceedsBuffer);
    assert_eq!(rejection.original().name(), "original");
    assert_eq!(rejection.original().name().as_ptr(), original_allocation);
    assert_eq!(rejection.original().batch_size(), 64);

    let (original, changes, cause) = rejection.into_parts();
    assert_eq!(cause, ConfigError::BatchExceedsBuffer);
    let updated = changes.buffer_limit(1_024).try_apply(original).unwrap();
    assert_eq!(updated.name(), "replacement");
    assert_eq!(updated.name().as_ptr(), replacement_allocation);
    assert_eq!(updated.batch_size(), 512);
    assert_eq!(updated.buffer_limit(), 1_024);
}

#[test]
fn empty_checked_patch_still_checks_the_original_candidate() {
    let original = WorkerConfig::builder().name("jobs").batch_size(512).build();
    let rejection = WorkerConfigPatch::new().try_apply(original).unwrap_err();
    assert_eq!(*rejection.error(), ConfigError::BatchExceedsBuffer);
    assert!(rejection.patch().is_empty());
    assert_eq!(rejection.original().batch_size(), 512);
}

#[test]
fn coordinated_updates_are_checked_as_one_complete_candidate() {
    let updated = WorkerConfigPatch::new()
        .batch_size(128)
        .buffer_limit(128)
        .try_apply(WorkerConfig::default())
        .unwrap();
    assert_eq!(updated.batch_size(), updated.buffer_limit());
    assert_eq!(updated.validate(), Ok(()));
}
