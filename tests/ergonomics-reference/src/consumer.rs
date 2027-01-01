//! Ordered message processing with explicit retry and checkpoint policy.
//!
//! This module processes one logical stream in memory. Its offsets are contiguous
//! integers, and `next_offset` always means the next delivery still needing a
//! terminal decision. It is a reference policy, not a Kafka client or a claim
//! about broker delivery guarantees.
//!
//! All options and input metadata are checked before the first handler call.
//! Processing stops before a record that exceeds a batch budget, or at a retry
//! that has attempts remaining. Rejects and exhausted retries are returned as
//! dead letters with their original borrowed payloads. A caller must durably
//! handle those outputs before persisting the returned checkpoint. This module
//! performs neither operation and cannot roll back effects inside a handler.
//!
//! ```
//! use ergonomics_reference::consumer::{
//!     process_batch_builder, Decision, Delivery, Topic,
//! };
//!
//! let topic: Topic = "orders.created".parse()?;
//! let records = [
//!     Delivery::builder().offset(40_u64).payload(b"first").build()?,
//!     Delivery::builder().offset(41_u64).payload(b"second").build()?,
//! ];
//! let report = process_batch_builder()
//!     .topic(&topic)
//!     .records(&records)
//!     .from_offset(40_u64)
//!     .handler(|_| Decision::Ack)
//!     .call()?;
//!
//! assert_eq!(report.next_offset().into_inner(), 42);
//! assert!(report.status().is_complete());
//! assert!(report.remaining().is_empty());
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

use std::time::Duration;

use ergonomics::{Access, Error, Variants, With};

mod extensions;
mod processing;
mod values;

pub use extensions::DeliveryBatchExt;
#[doc(hidden)]
pub use processing::__ergonomics_function_process_batch;
pub use processing::{process_batch, process_batch_builder, ProcessBatchBuilder};
pub use values::{Offset, Topic, TopicError};

/// A delivery borrows its payload and records a one-based attempt number.
///
/// The constructor and its generated builder share the positive-attempt check.
/// Empty payloads are valid. A stream-specific offset is supplied separately
/// from the topic because one batch belongs to one logical stream.
#[derive(Debug, Clone, Copy, Access)]
pub struct Delivery<'a> {
    /// Position of this delivery in the stream.
    #[get(copy)]
    offset: Offset,
    /// Original bytes, with the referent's lifetime preserved by the getter.
    #[get(copy)]
    payload: &'a [u8],
    /// One for the first delivery, increasing only on an explicit redelivery.
    #[get(copy)]
    attempt: u32,
}

#[ergonomics::builder]
impl<'a> Delivery<'a> {
    /// Construct a delivery. The builder defaults an omitted attempt to one.
    #[builder]
    pub fn new(
        #[builder(into)] offset: Offset,
        payload: &'a [u8],
        #[builder(default = 1)] attempt: u32,
    ) -> Result<Self, ConsumerError> {
        if attempt == 0 {
            return Err(ConsumerError::ZeroAttempt);
        }
        Ok(Self {
            offset,
            payload,
            attempt,
        })
    }
}

/// Batch policy, checked by process_batch before any handler invocation.
///
/// Defaults allow 64 calls and 64 KiB of payload per batch, with three total
/// attempts and a 100 ms retry delay. With methods configure an input value;
/// they do not bypass the processing boundary's validation. A zero retry delay
/// is allowed because this module returns a plan and never sleeps or loops.
#[derive(Debug, Clone, ergonomics::Default, Access, With)]
pub struct ConsumerOptions {
    /// Maximum handler invocations, including a retry or rejected delivery.
    #[default(64)]
    #[get(copy)]
    #[with]
    max_records: usize,
    /// Maximum payload bytes passed to the handler in this batch.
    #[default(65_536)]
    #[get(copy)]
    #[with]
    max_bytes: usize,
    /// Total attempts including the first, not a number of extra retries.
    #[default(3)]
    #[get(copy)]
    #[with]
    max_attempts: u32,
    /// Delay the caller should apply before an explicitly returned redelivery.
    #[default(Duration::from_millis(100))]
    #[get(copy)]
    #[with]
    retry_delay: Duration,
}

/// The handler's decision for one delivery.
#[derive(Debug, PartialEq, Eq, Variants)]
pub enum Decision {
    /// The handler completed its work for this delivery.
    #[variant(is)]
    Ack,
    /// Retain this delivery for another attempt, unless attempts are exhausted.
    #[variant(is, as_ref, try_into)]
    Retry(String),
    /// Route the delivery to the caller's dead-letter sink immediately.
    #[variant(is, as_ref, try_into)]
    Reject(String),
}

/// An explicit redelivery plan that retains the original borrowed bytes.
#[derive(Debug, Access)]
pub struct Retry<'a> {
    /// The failed attempt, before the next-attempt increment.
    #[get(copy)]
    delivery: Delivery<'a>,
    /// Attempt number to use for the next call.
    #[get(copy)]
    next_attempt: u32,
    /// Delay to apply outside this module.
    #[get(copy)]
    after: Duration,
    /// The handler's original reason.
    #[get(deref)]
    reason: String,
}

impl<'a> Retry<'a> {
    /// Create the next attempt without copying or reallocating its payload.
    pub fn redelivery(&self) -> Delivery<'a> {
        Delivery {
            offset: self.delivery.offset,
            payload: self.delivery.payload,
            attempt: self.next_attempt,
        }
    }
}

/// An output the caller must durably route before committing past its offset.
#[derive(Debug, Access)]
pub struct DeadLetter<'a> {
    /// Original delivery and borrowed payload.
    #[get(copy)]
    delivery: Delivery<'a>,
    /// The handler's original rejection or retry reason.
    #[get(deref)]
    reason: String,
    /// True for exhausted Retry decisions; false for explicit Reject decisions.
    #[get(copy)]
    attempts_exhausted: bool,
}

/// Why processing returned control to the caller.
#[derive(Debug, Variants)]
pub enum BatchStatus<'a> {
    /// Every supplied delivery reached a terminal decision.
    #[variant(is)]
    Complete,
    /// A record or payload-byte budget stopped processing before the next call.
    #[variant(is)]
    Limited,
    /// The failed delivery remains unresolved; its later suffix is unprocessed.
    #[variant(is, as_ref)]
    Retry(Retry<'a>),
}

/// A batch receipt whose payloads and unresolved suffix borrow the inputs.
///
/// next_offset is a proposed checkpoint: a caller must complete its durability
/// work for acknowledged records and returned dead letters before persisting it.
/// No external checkpoint or handler effect is committed by this value.
#[derive(Debug, Access)]
pub struct BatchReport<'a> {
    /// Stream identity supplied by the caller.
    #[get(copy)]
    topic: &'a Topic,
    /// Next delivery not yet given a terminal decision.
    #[get(copy)]
    next_offset: Offset,
    /// Number of handler calls, including the call that requested a retry.
    #[get(copy)]
    handled: usize,
    /// Sum of payload sizes supplied to those calls.
    #[get(copy)]
    handled_bytes: usize,
    /// Terminal failures that still require the caller's durable routing.
    #[get(deref)]
    #[into]
    dead_letters: Vec<DeadLetter<'a>>,
    /// Complete, budget-limited, or an explicit redelivery plan.
    #[get]
    status: BatchStatus<'a>,
    /// Original suffix, including the failed delivery when status is Retry.
    #[get(copy)]
    remaining: &'a [Delivery<'a>],
}

/// Invalid construction, configuration, or input metadata.
#[derive(Debug, PartialEq, Eq, Error)]
pub enum ConsumerError {
    /// Attempt numbers are one-based.
    #[error("delivery attempt must be greater than zero")]
    ZeroAttempt,
    /// A processing budget or attempt limit must be positive.
    #[error("{option} must be greater than zero")]
    ZeroOption { option: &'static str },
    /// The entire input must be contiguous from the supplied checkpoint.
    #[error("delivery {index} has offset {actual}; expected {expected}")]
    OffsetMismatch {
        index: usize,
        expected: Offset,
        actual: Offset,
    },
    /// Processing this offset could not produce a representable checkpoint.
    #[error("offset {offset} has no representable next checkpoint")]
    OffsetExhausted { offset: Offset },
    /// A caller supplied an attempt already beyond this policy's total limit.
    #[error("offset {offset} has attempt {attempt}; the configured maximum is {maximum}")]
    AttemptOutOfRange {
        offset: Offset,
        attempt: u32,
        maximum: u32,
    },
}
