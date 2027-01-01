//! Explicit normalization phases and ordered, reusable validation functions.

/// Maximum canonical application-name length, measured in bytes.
pub const MAX_CONSUMER_NAME_BYTES: usize = 64;

/// A canonical name used only as an application-local consumer registry key.
///
/// ASCII edge whitespace is removed before ASCII letters are lowercased. The
/// result must contain 1–64 ASCII letters, digits, dots, underscores, or hyphens.
/// Validation checks emptiness, byte length, and then the first unsupported
/// byte, in that order. Unicode whitespace is not trimmed or normalized.
///
/// The field is private. All external construction in this module's API uses
/// the generated checked constructor, including TryFrom and FromStr adapters.
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    ergonomics::Validated,
    ergonomics::Value,
    ergonomics::Display,
)]
#[validated(
    normalize(trim_ascii, lowercase_ascii),
    validate(nonempty, bounded, grammar),
    error = NameError,
    into,
)]
#[value(
    try_from = Self::new,
    from_str = Self::new,
    error = ConsumerNameRejection,
    as_ref(deref),
    into_inner,
)]
#[display(transparent)]
pub struct ConsumerName(String);

/// A validation rule rejected a fully normalized consumer-name candidate.
#[derive(Debug, PartialEq, Eq, ergonomics::Error)]
pub enum NameError {
    /// No bytes remain after trimming ASCII edge whitespace.
    #[error("consumer name must not be empty")]
    Empty,
    /// The normalized byte length exceeds the application limit.
    #[error("consumer name has {bytes} bytes; maximum is 64")]
    TooLong {
        /// Observed normalized byte length.
        bytes: usize,
    },
    /// The first byte outside the canonical ASCII grammar.
    #[error("consumer name contains an unsupported byte at index {index}")]
    UnsupportedByte {
        /// Zero-based byte index in the normalized candidate.
        index: usize,
    },
}

fn trim_ascii(mut value: String) -> String {
    let start = value
        .bytes()
        .position(|byte| !byte.is_ascii_whitespace())
        .unwrap_or(value.len());
    drop(value.drain(..start));
    let length = value
        .trim_end_matches(|ch: char| ch.is_ascii_whitespace())
        .len();
    value.truncate(length);
    value
}

fn lowercase_ascii(mut value: String) -> String {
    value.make_ascii_lowercase();
    value
}

fn nonempty(value: &str) -> Result<(), NameError> {
    if value.is_empty() {
        Err(NameError::Empty)
    } else {
        Ok(())
    }
}

fn bounded(value: &str) -> Result<(), NameError> {
    if value.len() > MAX_CONSUMER_NAME_BYTES {
        Err(NameError::TooLong { bytes: value.len() })
    } else {
        Ok(())
    }
}

fn grammar(value: &str) -> Result<(), NameError> {
    match value.bytes().position(|byte| {
        !byte.is_ascii_lowercase() && !byte.is_ascii_digit() && !matches!(byte, b'.' | b'_' | b'-')
    }) {
        Some(index) => Err(NameError::UnsupportedByte { index }),
        None => Ok(()),
    }
}
