//! Checked keys and owned payloads used by state transitions.

use ergonomics::{Access, Clone, Display, Eq, Error, Hash, Ord, PartialEq, PartialOrd, Value};

/// Maximum length of a logical key, measured in bytes.
pub const MAX_KEY_BYTES: usize = 128;

/// Maximum size of one payload. Empty payloads are valid values, not deletes.
pub const MAX_PAYLOAD_BYTES: usize = 1_048_576;

/// A logical key containing 1–128 ASCII letters, digits, `/`, `.`, `_`, or `-`.
///
/// Keys are case-sensitive and are neither trimmed nor normalized. A slash is
/// part of the logical key; it does not cause filesystem access or path handling.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Value, Display)]
#[value(
    try_from = Self::new,
    from_str = Self::new,
    error = KeyError,
    as_ref(deref),
    into_inner,
)]
#[display(transparent)]
pub struct Key(String);

impl Key {
    /// Validate the exact supplied string using the same policy as parsing and TryFrom.
    pub fn new(value: impl Into<String>) -> Result<Self, KeyError> {
        let value = value.into();
        if value.is_empty() {
            return Err(KeyError::Empty);
        }
        if value.len() > MAX_KEY_BYTES {
            return Err(KeyError::TooLong {
                length: value.len(),
                maximum: MAX_KEY_BYTES,
            });
        }
        if let Some(index) = value.bytes().position(|byte| {
            !byte.is_ascii_alphanumeric() && !matches!(byte, b'/' | b'.' | b'_' | b'-')
        }) {
            return Err(KeyError::InvalidByte { index });
        }
        Ok(Self(value))
    }
}

/// A key failed the documented byte grammar.
#[derive(Debug, PartialEq, Eq, Error)]
pub enum KeyError {
    /// A logical key cannot be empty.
    #[error("key must not be empty")]
    Empty,
    /// A key exceeded the size limit.
    #[error("key has {length} bytes; maximum is {maximum}")]
    TooLong {
        /// Observed byte length.
        length: usize,
        /// Allowed byte length.
        maximum: usize,
    },
    /// The first byte outside the allowed ASCII grammar.
    #[error("key contains an unsupported byte at index {index}")]
    InvalidByte {
        /// Zero-based byte index, not a Unicode character index.
        index: usize,
    },
}

/// Owned bytes whose size is at most [`MAX_PAYLOAD_BYTES`].
///
/// Construction moves the supplied Vec. Reading borrows it. Cloning a payload,
/// including through a snapshot, copies its bytes explicitly.
#[derive(Debug, Clone, PartialEq, Eq, Value)]
#[value(try_from = Self::new, error = PayloadError, as_ref(deref), into_inner)]
pub struct Payload(Vec<u8>);

impl Payload {
    /// Check the size without cloning the buffer. Empty bytes are accepted.
    pub fn new(bytes: Vec<u8>) -> Result<Self, PayloadError> {
        if bytes.len() > MAX_PAYLOAD_BYTES {
            return Err(PayloadError {
                length: bytes.len(),
                maximum: MAX_PAYLOAD_BYTES,
                bytes,
            });
        }
        Ok(Self(bytes))
    }
}

/// An oversized payload. The original allocation can be recovered with into_bytes.
#[derive(Debug, Error, Access)]
#[error("payload has {length} bytes; maximum is {maximum}")]
pub struct PayloadError {
    /// Observed byte length.
    #[get(copy)]
    length: usize,
    /// Allowed byte length.
    #[get(copy)]
    maximum: usize,
    /// Original bytes, retained even when validation fails.
    #[into]
    bytes: Vec<u8>,
}
