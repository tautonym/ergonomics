//! Owned, checked policy changes with recoverable rejected patches.
//!
//! A policy describes one stream's batch and buffering limits. It owns editable
//! metadata and borrows its immutable topic. Construction and patch application
//! share one validator; no resource is reconfigured and no queue is allocated.
//! The existing consumer still checks each concrete batch before handler effects.
//!
//! ```
//! use ergonomics_reference::consumer::Topic;
//! use ergonomics_reference::reconfiguration::{ConsumerPolicy, ConsumerPolicyPatch};
//!
//! let topic: Topic = "orders.created".parse().unwrap();
//! let policy = ConsumerPolicy::builder().topic(&topic).label("primary").build().unwrap();
//! let policy = ConsumerPolicyPatch::new()
//!     .max_records(512)
//!     .max_buffered_records(1024)
//!     .clear_label()
//!     .try_apply(policy)
//!     .unwrap();
//! assert_eq!(policy.max_records(), 512);
//! assert!(policy.label().is_none());
//! assert!(core::ptr::eq(policy.topic(), &topic));
//! ```

use ergonomics::{Access, Patch};

use crate::consumer::{ConsumerOptions, Topic};

mod errors;
mod validation;

pub use errors::PolicyError;

/// A validated batch policy and its immutable, caller-owned stream identity.
///
/// Only selected fields receive patch setters. The policy is deliberately not
/// Clone: rejected changes recover ownership of the original value and patch.
/// Buffering is a policy limit here, not a claim of a running queue or reservation.
#[derive(Debug, Access, Patch)]
#[patch(validate = Self::validate, error = PolicyError)]
pub struct ConsumerPolicy<'topic> {
    /// Stream identity is retained through every generated update.
    #[get(copy)]
    topic: &'topic Topic,
    /// Maximum handler calls in one processing pass.
    #[patch]
    #[get(copy)]
    max_records: usize,
    /// Caller-owned buffering must accommodate at least one full batch.
    #[patch]
    #[get(copy)]
    max_buffered_records: usize,
    /// Maximum payload bytes passed to handlers in one pass.
    #[patch]
    #[get(copy)]
    max_bytes: usize,
    /// Total permitted delivery attempts, including the first.
    #[patch]
    #[get(copy)]
    max_attempts: u32,
    /// Optional observer metadata, kept verbatim when nonblank.
    #[patch(into)]
    #[get]
    label: Option<String>,
}

#[ergonomics::builder]
impl<'topic> ConsumerPolicy<'topic> {
    /// Construct and validate the complete policy.
    ///
    /// The named builder defaults to 64 calls, 256 buffered records, 64 KiB of
    /// payload, three attempts, and no label. Direct callers supply each value.
    #[builder]
    pub fn new(
        topic: &'topic Topic,
        #[builder(default = 64)] max_records: usize,
        #[builder(default = 256)] max_buffered_records: usize,
        #[builder(default = 65_536)] max_bytes: usize,
        #[builder(default = 3)] max_attempts: u32,
        #[builder(into)] label: Option<String>,
    ) -> Result<Self, PolicyError> {
        let policy = Self {
            topic,
            max_records,
            max_buffered_records,
            max_bytes,
            max_attempts,
            label,
        };
        policy.validate()?;
        Ok(policy)
    }
}

impl ConsumerPolicy<'_> {
    /// Copy this policy's batch limits into the existing processing input.
    ///
    /// The consumer's default retry delay remains in effect. Buffer capacity
    /// and observer metadata belong to the caller and are not processing inputs.
    /// Editing the returned input later does not change this validated policy.
    pub fn consumer_options(&self) -> ConsumerOptions {
        ConsumerOptions::default()
            .with_max_records(self.max_records)
            .with_max_bytes(self.max_bytes)
            .with_max_attempts(self.max_attempts)
    }
}
