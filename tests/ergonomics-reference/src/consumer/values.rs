//! Checked stream identities and logical offsets.

use ergonomics::{Display, Error, Value};

/// A stream name containing 1–128 ASCII letters, digits, dots, underscores, or
/// hyphens. Input is validated exactly; whitespace is not silently trimmed.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Value, Display)]
#[value(try_from = Self::new, from_str = Self::new, error = TopicError, as_ref(deref), into_inner)]
#[display(transparent)]
pub struct Topic(String);

impl Topic {
    /// Validate an owned name or string-like input using the same rule as parsing.
    pub fn new(value: impl Into<String>) -> Result<Self, TopicError> {
        let value = value.into();
        if value.is_empty() {
            return Err(TopicError::Empty);
        }
        if value.len() > 128 {
            return Err(TopicError::TooLong { bytes: value.len() });
        }
        if !value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
        {
            return Err(TopicError::UnsupportedCharacters { value });
        }
        Ok(Self(value))
    }
}

/// A rejected stream name.
#[derive(Debug, PartialEq, Eq, Error)]
pub enum TopicError {
    /// A name must identify a stream.
    #[error("topic must not be empty")]
    Empty,
    /// The reference policy limits names to 128 bytes.
    #[error("topic has {bytes} bytes; the maximum is 128")]
    TooLong { bytes: usize },
    /// The original input is retained for the caller.
    #[error("topic {value:?} contains unsupported characters")]
    UnsupportedCharacters { value: String },
}

/// An offset in this module's contiguous, zero-based logical stream.
///
/// A checkpoint may equal u64::MAX, but that offset cannot be processed because
/// its next checkpoint is not representable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Value, Display)]
#[value(from, into_inner)]
#[display(transparent)]
pub struct Offset(pub(super) u64);
