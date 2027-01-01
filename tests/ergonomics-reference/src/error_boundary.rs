//! Convert borrowed validation data into leaf errors while retaining operational causes.
//!
//! Source selection does not redact messages or payloads. The callback owns its
//! effects; returning an error does not roll them back.
//!
//! ```
//! use ergonomics_reference::error_boundary::submit;
//! use std::error::Error;
//!
//! let request = submit("events", "32", |_| Ok(()))?;
//! assert_eq!(request.topic(), "events");
//! assert_eq!(request.limit().get(), 32);
//!
//! let rejected = submit("events", "0", |_| Ok(())).unwrap_err();
//! assert!(rejected.source().is_none());
//! assert!(rejected.to_string().contains('0'));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

use std::io;
use std::num::NonZeroU16;

mod error;
pub use error::{InvalidInput, RequestError};

/// Validated input retaining its exact borrowed topic.
#[derive(Debug, PartialEq, Eq, ergonomics::Access)]
pub struct Request<'input> {
    #[get(copy)]
    topic: &'input str,
    #[get(copy)]
    limit: NonZeroU16,
}

/// Validate topic and limit, then invoke the caller's write operation once.
///
/// A whitespace-only topic fails first. Other topics are preserved verbatim.
/// The limit uses Rust's `u16` parser and must be nonzero; it is not trimmed.
/// Rejected input is ordinary borrowed domain data with no causal error chain.
/// A write failure exposes the original I/O error as its source.
pub fn submit<'input>(
    topic: &'input str,
    limit: &'input str,
    write: impl FnOnce(&Request<'input>) -> io::Result<()>,
) -> Result<Request<'input>, RequestError<'input>> {
    let topic = validate_topic(topic)?;
    let limit = parse_limit(limit)?;
    let request = Request { topic, limit };
    write(&request)?;
    Ok(request)
}

fn validate_topic(topic: &str) -> Result<&str, InvalidInput<'_>> {
    if topic.trim().is_empty() {
        Err(InvalidInput::Topic(topic))
    } else {
        Ok(topic)
    }
}

fn parse_limit(limit: &str) -> Result<NonZeroU16, InvalidInput<'_>> {
    limit
        .parse::<u16>()
        .ok()
        .and_then(NonZeroU16::new)
        .ok_or(InvalidInput::Limit(limit))
}
