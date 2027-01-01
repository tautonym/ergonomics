//! One default policy, ordered record checks, and recoverable configuration updates.
//!
//! ```
//! use ergonomics_reference::worker_config::{WorkerConfig, WorkerConfigPatch};
//!
//! let config = WorkerConfig::builder().name("billing").build().checked()?;
//! assert_eq!(config.batch_size(), WorkerConfig::default().batch_size());
//!
//! let updated = WorkerConfigPatch::new()
//!     .batch_size(128)
//!     .buffer_limit(512)
//!     .try_apply(config)?;
//! assert_eq!(updated.name(), "billing");
//! assert_eq!(updated.batch_size(), 128);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

use std::time::Duration;

mod lookup;
pub use lookup::{environment_patch, ConfigReadError};

/// Authored field and cross-field failure policy, in validation order.
#[derive(Debug, PartialEq, Eq, ergonomics::Error)]
pub enum ConfigError {
    #[error("worker name must not be empty")]
    EmptyName,
    #[error("batch size must be positive")]
    BatchSize,
    #[error("buffer limit must be positive")]
    BufferLimit,
    #[error("retry delay must be positive and at most one minute")]
    RetryDelay,
    #[error("batch size exceeds the buffer limit")]
    BatchExceedsBuffer,
}

/// A configuration candidate. Call `checked` before accepting a built value.
#[derive(
    Debug,
    PartialEq,
    Eq,
    ergonomics::Default,
    ergonomics::Builder,
    ergonomics::Access,
    ergonomics::Validate,
    ergonomics::Patch,
)]
#[default(builder)]
#[validate(error = ConfigError, check(Self::consistent))]
#[patch(
    lookup(error = ConfigReadError),
    validate = Self::validate,
    error = ConfigError,
)]
pub struct WorkerConfig {
    #[default(String::from("worker"))]
    #[builder(into)]
    #[get(deref)]
    #[validate(nonempty_name)]
    #[patch(into, key = "WORKER_NAME", parse = lookup::name)]
    name: String,
    #[builder(default = 64)]
    #[get(copy)]
    #[validate(positive_batch)]
    #[patch(key = "WORKER_BATCH", parse = lookup::number)]
    batch_size: usize,
    #[builder(default = 256)]
    #[get(copy)]
    #[validate(positive_buffer)]
    #[patch(key = "WORKER_BUFFER", parse = lookup::number)]
    buffer_limit: usize,
    #[builder(default = Duration::from_millis(250))]
    #[get(copy)]
    #[validate(valid_delay)]
    #[patch(key = "WORKER_RETRY_MS", parse = lookup::delay)]
    retry_delay: Duration,
}

impl WorkerConfig {
    /// Validate at an explicit owned boundary; an error drops this candidate.
    pub fn checked(self) -> Result<Self, ConfigError> {
        self.validate()?;
        Ok(self)
    }

    fn consistent(&self) -> Result<(), ConfigError> {
        if self.batch_size > self.buffer_limit {
            Err(ConfigError::BatchExceedsBuffer)
        } else {
            Ok(())
        }
    }
}

fn nonempty_name(value: &str) -> Result<(), ConfigError> {
    if value.is_empty() {
        Err(ConfigError::EmptyName)
    } else {
        Ok(())
    }
}

fn positive_batch(value: &usize) -> Result<(), ConfigError> {
    if *value == 0 {
        Err(ConfigError::BatchSize)
    } else {
        Ok(())
    }
}

fn positive_buffer(value: &usize) -> Result<(), ConfigError> {
    if *value == 0 {
        Err(ConfigError::BufferLimit)
    } else {
        Ok(())
    }
}

fn valid_delay(value: &Duration) -> Result<(), ConfigError> {
    if value.is_zero() || *value > Duration::from_secs(60) {
        Err(ConfigError::RetryDelay)
    } else {
        Ok(())
    }
}
