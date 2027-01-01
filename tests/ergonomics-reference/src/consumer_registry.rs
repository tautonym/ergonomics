//! Canonical application names select an existing consumer workflow.
//!
//! Name construction trims ASCII edge whitespace, lowercases ASCII, and checks
//! the resulting bytes before a registry can change or a handler can run. The
//! registry borrows exact stream topics and calls the existing batch processor.
//! It performs no broker interaction, persistence, or automatic retry.
//!
//! ```
//! use ergonomics_reference::consumer::{ConsumerOptions, Decision, Delivery, Topic};
//! use ergonomics_reference::consumer_registry::ConsumerRegistry;
//!
//! let topic: Topic = "orders.created".parse()?;
//! let mut registry = ConsumerRegistry::new();
//! registry.register("  BILLING  ", &topic)?;
//! let records = [Delivery::builder().offset(7_u64).payload(b"order").build()?];
//! let report = registry.process(
//!     "billing", &records, 7_u64.into(), |_| Decision::Ack,
//!     ConsumerOptions::default(),
//! )?;
//! assert!(core::ptr::eq(report.topic(), &topic));
//! assert_eq!(report.next_offset().into_inner(), 8);
//! assert!(report.status().is_complete());
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

use std::collections::BTreeMap;

use crate::consumer::{
    process_batch, BatchReport, ConsumerOptions, Decision, Delivery, Offset, Topic,
};

mod errors;
mod names;

pub use errors::RegistryError;
pub use names::{ConsumerName, ConsumerNameRejection, NameError, MAX_CONSUMER_NAME_BYTES};

/// An in-memory association between canonical names and caller-owned topics.
///
/// Registration never changes a topic's exact byte identity. Several different
/// consumer names may select the same topic. One canonical consumer name may be
/// registered only once, including when the second registration uses the same
/// topic. All validation and duplicate checks precede insertion.
#[derive(Debug, Default)]
pub struct ConsumerRegistry<'topic> {
    topics: BTreeMap<ConsumerName, &'topic Topic>,
}

impl<'topic> ConsumerRegistry<'topic> {
    /// Create an empty registry. The registered topics stay owned by the caller.
    pub fn new() -> Self {
        Self::default()
    }

    /// Number of registered canonical names.
    pub fn len(&self) -> usize {
        self.topics.len()
    }

    /// Whether the registry has no names.
    pub fn is_empty(&self) -> bool {
        self.topics.is_empty()
    }

    /// Validate and canonicalize a name before registering its topic.
    ///
    /// On failure, the registry is unchanged. An invalid name retains its
    /// normalized candidate in ConsumerNameRejection; a duplicate error owns
    /// the normalized name from this attempted registration. Neither error
    /// claims to recover the input bytes consumed by normalization.
    pub fn register(
        &mut self,
        name: impl Into<String>,
        topic: &'topic Topic,
    ) -> Result<(), RegistryError> {
        let name = ConsumerName::new(name)?;
        if self.topics.contains_key(&name) {
            return Err(RegistryError::DuplicateName { name });
        }
        self.topics.insert(name, topic);
        Ok(())
    }

    /// Validate the lookup name and borrow its exact registered topic.
    ///
    /// The result borrows the caller-owned topic, so it may outlive this
    /// registry. Unknown-name errors own the normalized attempted lookup key.
    pub fn topic(&self, name: impl Into<String>) -> Result<&'topic Topic, RegistryError> {
        let name = ConsumerName::new(name)?;
        self.topics
            .get(&name)
            .copied()
            .ok_or(RegistryError::UnknownName { name })
    }

    /// Resolve the name before delegating to the existing batch processor.
    ///
    /// Invalid and unknown names return before any handler call. The processor
    /// then performs its usual complete-input preflight before effects. Its
    /// options, retry decisions, borrowed outputs, and proposed checkpoint are
    /// preserved. The caller must durably handle outputs before committing that
    /// checkpoint; this method does not persist or advance external state.
    pub fn process<'records, H>(
        &self,
        name: impl Into<String>,
        records: &'records [Delivery<'records>],
        from_offset: Offset,
        handler: H,
        options: ConsumerOptions,
    ) -> Result<BatchReport<'records>, RegistryError>
    where
        'topic: 'records,
        H: FnMut(&Delivery<'records>) -> Decision,
    {
        let topic = self.topic(name)?;
        Ok(process_batch(
            topic,
            records,
            from_offset,
            handler,
            options,
        )?)
    }
}
