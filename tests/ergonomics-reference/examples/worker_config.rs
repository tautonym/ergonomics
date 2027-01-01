use ergonomics_reference::worker_config::{ConfigError, WorkerConfig, WorkerConfigPatch};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = WorkerConfig::builder().name("billing").build().checked()?;
    let rejection = WorkerConfigPatch::new()
        .batch_size(512)
        .try_apply(config)
        .unwrap_err();
    let (original, changes, error) = rejection.into_parts();
    assert_eq!(error, ConfigError::BatchExceedsBuffer);

    let updated = changes.buffer_limit(1_024).try_apply(original)?;
    println!(
        "{}: batch {}, buffer {}",
        updated.name(),
        updated.batch_size(),
        updated.buffer_limit()
    );
    Ok(())
}
