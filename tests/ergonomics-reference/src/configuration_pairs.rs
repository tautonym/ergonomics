//! Ordered command or environment pairs with one final acceptance boundary.

/// Parsing, key selection, and validation retain distinct application errors.
#[derive(Debug, PartialEq, Eq, ergonomics::Error)]
pub enum ConfigError {
    #[error("invalid number for {0}")]
    Number(&'static str),
    #[error("unknown configuration key: {0}")]
    Unknown(String),
    #[error("minimum exceeds maximum")]
    Order,
}

/// A candidate assembled from one or more ordered inputs.
#[derive(Debug, PartialEq, Eq, ergonomics::Default, ergonomics::Patch, ergonomics::Validate)]
#[patch(lookup(error = ConfigError, pair))]
#[validate(error = ConfigError, check(Self::ordered))]
pub struct Limits {
    #[default(10)]
    #[patch(key = "MIN", parse = number)]
    pub minimum: u16,
    #[default(20)]
    #[patch(key = "MAX", parse = number)]
    pub maximum: u16,
    #[patch(key = "LABEL", parse = label)]
    pub label: Option<String>,
}

impl Limits {
    fn ordered(&self) -> Result<(), ConfigError> {
        if self.minimum > self.maximum {
            Err(ConfigError::Order)
        } else {
            Ok(())
        }
    }
}

fn number(key: &'static str, value: &str) -> Result<u16, ConfigError> {
    value.parse().map_err(|_| ConfigError::Number(key))
}

fn label(_: &'static str, value: &str) -> Result<Option<String>, ConfigError> {
    Ok((!value.is_empty()).then(|| value.to_owned()))
}

/// Parse each supplied pair in order; accept the final configuration once.
///
/// Later valid duplicates replace earlier values. An earlier parse failure is
/// still an error. Rejected candidates are consumed; use checked Patch application
/// when a workflow must recover its original owner and pending changes.
pub fn apply_pairs<K, V>(
    mut candidate: Limits,
    pairs: impl IntoIterator<Item = (K, V)>,
) -> Result<Limits, ConfigError>
where
    K: AsRef<str>,
    V: AsRef<str>,
{
    for (key, value) in pairs {
        let key = key.as_ref();
        let patch = LimitsPatch::try_from_pair(key, value)?
            .ok_or_else(|| ConfigError::Unknown(key.to_owned()))?;
        candidate = patch.apply(candidate);
    }
    candidate.validate()?;
    Ok(candidate)
}
