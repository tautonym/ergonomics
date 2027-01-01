//! Delivery-slice operations sharing the existing preflight and processing policy.

use super::{BatchReport, ConsumerError, ConsumerOptions, Decision, Delivery, Offset, Topic};

/// Validation and processing for a borrowed slice of one stream's deliveries.
///
/// Import this trait for method syntax. Validation observes the supplied inputs;
/// it does not reserve capacity or produce a lasting permission to process them.
/// Every process call validates its actual inputs before invoking its handler.
#[ergonomics::extension(pub DeliveryBatchExt)]
impl<'payload> [Delivery<'payload>] {
    /// Check options, contiguous offsets, attempt limits, and checkpoint capacity.
    ///
    /// The entire slice is checked, including records beyond a processing budget.
    /// Option errors come first; each record then checks offset, attempt, and its
    /// representable successor in that order. No handler runs and nothing mutates.
    fn validate_batch(
        &self,
        from_offset: Offset,
        options: &ConsumerOptions,
    ) -> Result<(), ConsumerError> {
        for (option, is_zero) in [
            ("max_records", options.max_records == 0),
            ("max_bytes", options.max_bytes == 0),
            ("max_attempts", options.max_attempts == 0),
        ] {
            if is_zero {
                return Err(ConsumerError::ZeroOption { option });
            }
        }

        let mut expected = from_offset;
        for (index, delivery) in self.iter().enumerate() {
            if delivery.offset != expected {
                return Err(ConsumerError::OffsetMismatch {
                    index,
                    expected,
                    actual: delivery.offset,
                });
            }
            if delivery.attempt > options.max_attempts {
                return Err(ConsumerError::AttemptOutOfRange {
                    offset: delivery.offset,
                    attempt: delivery.attempt,
                    maximum: options.max_attempts,
                });
            }
            expected = Offset(
                expected
                    .0
                    .checked_add(1)
                    .ok_or(ConsumerError::OffsetExhausted {
                        offset: delivery.offset,
                    })?,
            );
        }
        Ok(())
    }

    /// Process through the same operation used by the direct and named calls.
    ///
    /// The report borrows this slice and the topic for the selected batch lifetime.
    /// Payload bytes may live longer. Handler effects and proposed checkpoint
    /// durability retain the policy documented by [`super::process_batch`].
    fn process_batch<'batch, H>(
        &'batch self,
        topic: &'batch Topic,
        from_offset: Offset,
        handler: H,
        options: ConsumerOptions,
    ) -> Result<BatchReport<'batch>, ConsumerError>
    where
        'payload: 'batch,
        H: FnMut(&Delivery<'batch>) -> Decision,
    {
        super::process_batch(topic, self, from_offset, handler, options)
    }
}
