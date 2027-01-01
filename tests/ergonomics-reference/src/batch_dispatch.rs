//! Named batch inputs with concrete iterators, callbacks, and futures.
//!
//! The queue records messages locally. Authored validation completes before a
//! batch is committed; iterator and callback effects remain the caller's own.
//!
//! ```
//! use ergonomics_reference::batch_dispatch::BatchQueue;
//! let mut queue = BatchQueue::new();
//! let messages = queue.append_builder::<u8>()
//!     .items([1, 2])
//!     .encode(|value| format!("event-{value}"))
//!     .call()?;
//! assert_eq!(messages, ["event-1", "event-2"]);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

use std::future::Future;

mod types;
pub use types::BatchError;

/// A local queue with atomic batch insertion and application-authored encoding.
#[derive(Debug, Default)]
pub struct BatchQueue {
    messages: Vec<String>,
}

#[ergonomics::builder]
impl BatchQueue {
    /// Maximum batch size used when a named call omits its limit.
    pub const DEFAULT_LIMIT: usize = 8;

    /// Create an empty queue.
    pub fn new() -> Self {
        Self::default()
    }

    /// Number of committed messages.
    pub fn len(&self) -> usize {
        self.messages.len()
    }

    /// Whether the queue contains any committed messages.
    pub fn is_empty(&self) -> bool {
        self.messages.is_empty()
    }

    /// All committed messages, in insertion order.
    pub fn messages(&self) -> &[String] {
        &self.messages
    }

    /// Encode and validate a batch before appending it to the queue.
    ///
    /// A zero limit rejects before iteration. At most `limit + 1` items are
    /// consumed, and the extra item is rejected before encoding. Callback
    /// effects are not rolled back when validation rejects a candidate batch.
    #[builder]
    pub fn append<T>(
        &mut self,
        items: impl IntoIterator<Item = T>,
        mut encode: impl FnMut(T) -> String,
        #[builder(default = Self::DEFAULT_LIMIT)] limit: usize,
    ) -> Result<&[String], BatchError> {
        if limit == 0 {
            return Err(BatchError::ZeroLimit);
        }
        let mut pending = Vec::new();
        for item in items {
            if pending.len() == limit {
                return Err(BatchError::TooMany { limit });
            }
            let message = encode(item);
            if message.trim().is_empty() {
                return Err(BatchError::BlankMessage {
                    index: pending.len(),
                });
            }
            pending.push(message);
        }
        if pending.is_empty() {
            return Err(BatchError::EmptyBatch);
        }
        let start = self.messages.len();
        self.messages.extend(pending);
        Ok(&self.messages[start..])
    }

    /// Await the caller's prerequisite, then apply ordinary batch validation.
    ///
    /// Cancellation before the prerequisite completes inserts nothing. The
    /// supplied future retains its own side effects and cancellation behavior.
    #[builder]
    pub async fn append_after<T>(
        &mut self,
        ready: impl Future<Output = ()>,
        items: impl IntoIterator<Item = T>,
        encode: impl FnMut(T) -> String,
        #[builder(default = Self::DEFAULT_LIMIT)] limit: usize,
    ) -> Result<&[String], BatchError> {
        ready.await;
        self.append(items, encode, limit)
    }
}
