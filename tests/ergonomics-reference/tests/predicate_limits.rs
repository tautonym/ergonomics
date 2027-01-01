use ergonomics_reference::predicate_limits::{FileLimits, LimitsError, RateLimit};
use std::time::Duration;

#[test]
fn rate_limit_checks_are_explicit_and_ordered() {
    let config = RateLimit {
        requests: 0,
        window: Duration::ZERO,
    };
    assert_eq!(config.validate(), Err(LimitsError::ZeroRequests));
    let config = RateLimit {
        requests: 10,
        window: Duration::ZERO,
    };
    assert_eq!(config.validate(), Err(LimitsError::ZeroWindow));
    let config = RateLimit {
        requests: 10,
        window: Duration::from_secs(1),
    };
    assert_eq!(config.validate(), Ok(()));
}

#[test]
fn field_predicates_precede_file_limit_relationships() {
    let empty = FileLimits {
        chunk_bytes: 0,
        file_bytes: 0,
    };
    assert_eq!(empty.validate(), Err(LimitsError::ZeroChunk));
    let inverted = FileLimits {
        chunk_bytes: 8,
        file_bytes: 4,
    };
    assert_eq!(inverted.validate(), Err(LimitsError::ChunkExceedsFile));
    let accepted = FileLimits {
        chunk_bytes: 4,
        file_bytes: 8,
    };
    assert_eq!(accepted.validate(), Ok(()));
}
