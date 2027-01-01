//! Named listener registration with ordinary validation and local state.
//!
//! This module records listener intent in memory. It opens no connection and
//! starts no task; applications supply any asynchronous prerequisite.
//!
//! ```
//! use ergonomics_reference::listener_registry::{ListenerConfig, ListenerRegistry};
//! let mut registry = ListenerRegistry::new();
//! let registered = registry.register_builder()
//!     .name("events")
//!     .config(ListenerConfig { max_in_flight: 8 })
//!     .channel("work_done")
//!     .call()?;
//! assert_eq!(registered.retry_delay, ListenerRegistry::DEFAULT_RETRY_DELAY);
//! assert_eq!(registry.len(), 1);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

use std::future::Future;
use std::time::Duration;

mod types;
pub use types::{ListenerConfig, Registration, RegistryError};

/// Local listener declarations; validation precedes every insertion.
#[derive(Debug, Default)]
pub struct ListenerRegistry {
    registrations: Vec<Registration>,
}

#[ergonomics::builder]
impl ListenerRegistry {
    /// Delay used when a named call omits the retry input.
    pub const DEFAULT_RETRY_DELAY: Duration = Duration::from_secs(2);

    /// Create an empty registry.
    pub fn new() -> Self {
        Self::default()
    }

    /// Number of committed registrations.
    pub fn len(&self) -> usize {
        self.registrations.len()
    }

    /// Whether the registry is empty.
    pub fn is_empty(&self) -> bool {
        self.registrations.is_empty()
    }

    /// Validate every input before insertion and borrow the stored registration.
    #[builder]
    pub fn register(
        &mut self,
        #[builder(into)] name: String,
        config: ListenerConfig,
        #[builder(into)] channel: String,
        #[builder(default = Self::DEFAULT_RETRY_DELAY)] retry_delay: Duration,
    ) -> Result<&Registration, RegistryError> {
        if name.is_empty() {
            return Err(RegistryError::EmptyName);
        }
        if channel.is_empty() {
            return Err(RegistryError::EmptyChannel);
        }
        if config.max_in_flight == 0 {
            return Err(RegistryError::ZeroConcurrency);
        }
        if retry_delay.is_zero() {
            return Err(RegistryError::ZeroRetryDelay);
        }
        if self.registrations.iter().any(|item| item.name == name) {
            return Err(RegistryError::DuplicateName { name });
        }
        let index = self.registrations.len();
        self.registrations.push(Registration {
            name,
            config,
            channel,
            retry_delay,
        });
        Ok(&self.registrations[index])
    }

    /// Look up the exact name, borrowing the entry rather than the lookup text.
    #[builder]
    pub fn lookup<'name>(&self, name: &'name str) -> Option<&Registration> {
        self.registrations.iter().find(|item| item.name == name)
    }

    /// Consume the registry, optionally ordering its owned entries by name.
    #[builder]
    pub fn into_registrations(
        mut self,
        #[builder(default = false)] sorted: bool,
    ) -> Vec<Registration> {
        if sorted {
            self.registrations
                .sort_by(|left, right| left.name.cmp(&right.name));
        }
        self.registrations
    }

    /// Await the caller's prerequisite, then apply the same registration policy.
    ///
    /// Dropping the call before the prerequisite completes inserts nothing.
    /// The supplied future retains its own effects and cancellation behavior.
    #[builder]
    pub async fn register_after<G>(
        &mut self,
        ready: G,
        #[builder(into)] name: String,
        config: ListenerConfig,
        #[builder(into)] channel: String,
        #[builder(default = Self::DEFAULT_RETRY_DELAY)] retry_delay: Duration,
    ) -> Result<&Registration, RegistryError>
    where
        G: Future<Output = ()>,
    {
        ready.await;
        self.register(name, config, channel, retry_delay)
    }
}
