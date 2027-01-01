use ergonomics_reference::worker_config::{ConfigError, WorkerConfig, WorkerConfigPatch};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let original = WorkerConfig::builder().name("billing").build().checked()?;
    let values = [("WORKER_BATCH", "512"), ("WORKER_BUFFER", "128")];
    let patch = WorkerConfigPatch::try_from_lookup(|key| {
        Ok(values
            .iter()
            .find(|(name, _)| *name == key)
            .map(|(_, text)| *text))
    })?;

    let rejected = patch.try_apply(original).unwrap_err();
    assert_eq!(rejected.error(), &ConfigError::BatchExceedsBuffer);
    let (original, requested, _) = rejected.into_parts();
    let accepted = requested.buffer_limit(1_024).try_apply(original)?;

    assert_eq!(accepted.name(), "billing");
    assert_eq!(accepted.batch_size(), 512);
    assert_eq!(accepted.buffer_limit(), 1_024);
    println!(
        "{}: batch {}, buffer {}",
        accepted.name(),
        accepted.batch_size(),
        accepted.buffer_limit()
    );
    Ok(())
}
