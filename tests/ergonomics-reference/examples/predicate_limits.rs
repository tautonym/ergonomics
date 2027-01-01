//! Explicit configuration acceptance for two independent domains.

use ergonomics_reference::predicate_limits::{FileLimits, LimitsError, RateLimit};
use std::time::Duration;

fn main() -> Result<(), LimitsError> {
    let rate = RateLimit {
        requests: 120,
        window: Duration::from_secs(60),
    };
    rate.validate()?;
    let files = FileLimits {
        chunk_bytes: 4096,
        file_bytes: 1024 * 1024,
    };
    files.validate()?;
    println!(
        "accepted {} requests per {:?}; chunk size {} bytes",
        rate.requests, rate.window, files.chunk_bytes
    );
    Ok(())
}
