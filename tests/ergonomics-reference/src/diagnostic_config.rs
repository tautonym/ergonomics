//! PostgreSQL-style options with an auditable Debug policy.
//!
//! This is a standalone configuration reference, not a database client.
//! Endpoint and application identity stay hidden; operational limits remain visible.
//!
//! ```
//! use ergonomics_reference::diagnostic_config::PgConfig;
//!
//! let config = PgConfig::builder()
//!     .endpoint("postgres://private.example/billing")
//!     .application_name("billing")
//!     .build();
//! let debug = format!("{config:?}");
//! assert!(debug.contains("max_connections: 8"));
//! assert!(!debug.contains("private.example"));
//! ```

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PgTls {
    Required,
    Disabled,
}

#[derive(Debug, ergonomics::Default)]
pub struct PoolLimits {
    #[default(8)]
    pub max_connections: u16,
    #[default(250)]
    pub acquire_timeout_ms: u64,
}

#[derive(ergonomics::Debug, ergonomics::Default)]
#[debug(explicit)]
pub struct PgSession {
    #[debug(show)]
    pub statement_timeout_ms: u64,
    #[debug(redact)]
    pub tenant: Option<String>,
}

#[derive(ergonomics::Debug, ergonomics::Builder, ergonomics::Access)]
#[debug(explicit)]
pub struct PgConfig<E> {
    #[debug(redact)]
    #[get]
    endpoint: E,
    #[debug(redact)]
    #[builder(into)]
    #[get(deref)]
    application_name: String,
    #[debug(show)]
    #[builder(default = PgTls::Required)]
    #[get(copy)]
    tls: PgTls,
    #[debug(show)]
    #[builder(default)]
    #[get]
    limits: PoolLimits,
    #[debug(show)]
    #[builder(default)]
    #[get]
    session: PgSession,
}
