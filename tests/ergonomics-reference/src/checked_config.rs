//! Checked PostgreSQL-style configuration with explicit, reusable field rules.
//!
//! ```
//! use ergonomics_reference::checked_config::{PgConfig, PgSession};
//! use std::time::Duration;
//!
//! let config = PgConfig::default()
//!     .with_session(PgSession {
//!         statement_timeout: Duration::from_secs(10),
//!         read_only: true,
//!     })?
//!     .with_acquire_timeout(Duration::from_millis(500))?
//!     .with_application_name("billing-worker")?;
//! assert!(config.session().read_only);
//! assert_eq!(config.application_name(), Some("billing-worker"));
//! # Ok::<(), ergonomics_reference::checked_config::ConfigError>(())
//! ```

use std::time::Duration;

#[derive(Debug, PartialEq, Eq, ergonomics::Error)]
pub enum ConfigError {
    #[error("statement timeout must be greater than zero and at most five minutes")]
    StatementTimeout,
    #[error("acquire timeout must be greater than zero and at most one minute")]
    AcquireTimeout,
    #[error("application name must be 1–64 ASCII letters, digits, hyphens, or underscores")]
    ApplicationName,
}

/// A session candidate; callers may check it independently or pass it to With.
#[derive(Debug, PartialEq, Eq, ergonomics::Default)]
pub struct PgSession {
    #[default(Duration::from_secs(30))]
    pub statement_timeout: Duration,
    pub read_only: bool,
}

impl PgSession {
    pub fn validate(&self) -> Result<(), ConfigError> {
        if self.statement_timeout.is_zero() || self.statement_timeout > Duration::from_secs(300) {
            Err(ConfigError::StatementTimeout)
        } else {
            Ok(())
        }
    }
}

#[derive(Debug, ergonomics::Default, ergonomics::Access, ergonomics::With)]
pub struct PgConfig {
    #[get]
    #[with(validate = PgSession::validate, error = ConfigError)]
    session: PgSession,
    #[default(Duration::from_secs(2))]
    #[get(copy)]
    #[with(validate = Self::validate_acquire_timeout, error = ConfigError)]
    acquire_timeout: Duration,
    #[get(option_deref)]
    #[with(some, into, validate = application_name, error = ConfigError)]
    application_name: Option<String>,
    #[get(copy)]
    #[with]
    metrics_enabled: bool,
}

impl PgConfig {
    fn validate_acquire_timeout(value: &Duration) -> Result<(), ConfigError> {
        if value.is_zero() || *value > Duration::from_secs(60) {
            Err(ConfigError::AcquireTimeout)
        } else {
            Ok(())
        }
    }
}

fn application_name(value: &str) -> Result<(), ConfigError> {
    if value.is_empty()
        || value.len() > 64
        || !value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
    {
        Err(ConfigError::ApplicationName)
    } else {
        Ok(())
    }
}
