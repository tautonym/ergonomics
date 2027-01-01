use std::time::Duration;

/// Application-owned limits checked when registration is committed.
#[derive(Debug, PartialEq, Eq)]
pub struct ListenerConfig {
    pub max_in_flight: usize,
}

/// A validated local declaration, with no connection or worker attached.
#[derive(Debug, PartialEq, Eq)]
pub struct Registration {
    pub name: String,
    pub config: ListenerConfig,
    pub channel: String,
    pub retry_delay: Duration,
}

#[derive(Debug, PartialEq, Eq, ergonomics::Error)]
pub enum RegistryError {
    #[error("listener name cannot be empty")]
    EmptyName,
    #[error("listener channel cannot be empty")]
    EmptyChannel,
    #[error("listener concurrency must be positive")]
    ZeroConcurrency,
    #[error("listener retry delay must be positive")]
    ZeroRetryDelay,
    #[error("listener {name} is already registered")]
    DuplicateName { name: String },
}
