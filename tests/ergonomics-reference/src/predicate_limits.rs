//! Local predicates and whole-record checks share an explicit acceptance boundary.

use std::time::Duration;

/// Application error vocabulary, independent of the validation mechanism.
#[derive(Debug, PartialEq, Eq, ergonomics::Error)]
pub enum LimitsError {
    #[error("request count must be positive")]
    ZeroRequests,
    #[error("window must be positive")]
    ZeroWindow,
    #[error("chunk size must be positive")]
    ZeroChunk,
    #[error("file size must be positive")]
    ZeroFile,
    #[error("chunk size exceeds the file size limit")]
    ChunkExceedsFile,
}

/// Rate-limit configuration remains an ordinary record until explicitly checked.
#[derive(ergonomics::Validate)]
#[validate(error = LimitsError)]
pub struct RateLimit {
    #[validate(predicate = |value| *value != 0, error = LimitsError::ZeroRequests)]
    pub requests: u32,
    #[validate(predicate = |value| !value.is_zero(), error = LimitsError::ZeroWindow)]
    pub window: Duration,
}

/// File-processing bounds combine local checks with a whole-record relationship.
#[derive(ergonomics::Validate)]
#[validate(error = LimitsError, check(Self::ordered))]
pub struct FileLimits {
    #[validate(predicate = |value| *value != 0, error = LimitsError::ZeroChunk)]
    pub chunk_bytes: usize,
    #[validate(predicate = |value| *value != 0, error = LimitsError::ZeroFile)]
    pub file_bytes: usize,
}

impl FileLimits {
    fn ordered(&self) -> Result<(), LimitsError> {
        if self.chunk_bytes <= self.file_bytes {
            Ok(())
        } else {
            Err(LimitsError::ChunkExceedsFile)
        }
    }
}
