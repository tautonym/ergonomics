//! Explicit text parsing and an optional process-environment adapter.

use std::env::VarError;
use std::time::Duration;

use super::WorkerConfigPatch;

/// Reading errors name the key without retaining its potentially sensitive value.
#[derive(Debug, PartialEq, Eq, ergonomics::Error)]
pub enum ConfigReadError {
    #[error("configuration key {key} is not Unicode")]
    NonUnicode { key: &'static str },
    #[error("configuration key {key} expects {expected}")]
    InvalidValue {
        key: &'static str,
        expected: &'static str,
    },
}

/// Read selected keys from the process environment into an unapplied patch.
///
/// Missing keys stage no change. This authored adapter performs the I/O;
/// parsing alone does not validate or install a complete configuration.
pub fn environment_patch() -> Result<WorkerConfigPatch, ConfigReadError> {
    WorkerConfigPatch::try_from_lookup(|key| environment_value(key, std::env::var(key)))
}

fn environment_value(
    key: &'static str,
    result: Result<String, VarError>,
) -> Result<Option<String>, ConfigReadError> {
    match result {
        Ok(value) => Ok(Some(value)),
        Err(VarError::NotPresent) => Ok(None),
        Err(VarError::NotUnicode(_)) => Err(ConfigReadError::NonUnicode { key }),
    }
}

pub(super) fn name(_: &'static str, text: &str) -> Result<String, ConfigReadError> {
    Ok(text.to_owned())
}

pub(super) fn number(key: &'static str, text: &str) -> Result<usize, ConfigReadError> {
    text.parse().map_err(|_| ConfigReadError::InvalidValue {
        key,
        expected: "a nonnegative integer",
    })
}

pub(super) fn delay(key: &'static str, text: &str) -> Result<Duration, ConfigReadError> {
    let milliseconds = text.parse().map_err(|_| ConfigReadError::InvalidValue {
        key,
        expected: "milliseconds as a nonnegative integer",
    })?;
    Ok(Duration::from_millis(milliseconds))
}

#[cfg(test)]
#[path = "lookup_tests.rs"]
mod tests;
