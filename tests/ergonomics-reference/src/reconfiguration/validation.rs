//! Validate the combined candidate in one deliberate order.

use super::{ConsumerPolicy, PolicyError};

impl ConsumerPolicy<'_> {
    pub(super) fn validate(&self) -> Result<(), PolicyError> {
        if self.max_records == 0 {
            return Err(PolicyError::ZeroRecords);
        }
        if self.max_buffered_records < self.max_records {
            return Err(PolicyError::BufferTooSmall {
                batch: self.max_records,
                buffered: self.max_buffered_records,
            });
        }
        if self.max_bytes == 0 {
            return Err(PolicyError::ZeroBytes);
        }
        if self.max_attempts == 0 {
            return Err(PolicyError::ZeroAttempts);
        }
        if self
            .label
            .as_ref()
            .is_some_and(|label| label.trim().is_empty())
        {
            return Err(PolicyError::BlankLabel);
        }
        Ok(())
    }
}
