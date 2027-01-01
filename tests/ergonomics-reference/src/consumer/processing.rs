//! Batch validation, ordered decisions, and checkpoint planning.

use super::{
    BatchReport, BatchStatus, ConsumerError, ConsumerOptions, DeadLetter, Decision, Delivery,
    DeliveryBatchExt, Offset, Retry, Topic,
};

/// Process one contiguous stream prefix using a caller-owned handler.
///
/// Configuration and every supplied record's metadata are validated before any
/// handler call, including records beyond the processing budget. Processing then
/// stops before a budget would be exceeded. A retry with attempts remaining stops
/// at that offset and retains the whole suffix. Rejects and exhausted retries
/// become dead-letter outputs and count as terminal decisions for the proposed
/// checkpoint. The caller is responsible for durably handling those outputs.
///
/// The handler runs at most once per visited delivery. Its ordinary effects and
/// panics are not rolled back or caught. There is no sleeping, background task,
/// automatic redelivery, broker interaction, or checkpoint persistence.
///
/// ```
/// use ergonomics_reference::consumer::{
///     process_batch_builder, ConsumerOptions, Decision, Delivery, Topic,
/// };
/// use std::time::Duration;
///
/// let topic: Topic = "audit.events".parse()?;
/// let records = [Delivery::builder().offset(7_u64).payload(b"event").build()?];
/// let report = process_batch_builder()
///     .topic(&topic)
///     .records(&records)
///     .from_offset(7_u64)
///     .options(ConsumerOptions::default().with_retry_delay(Duration::from_secs(1)))
///     .handler(|_| Decision::Retry("temporarily busy".into()))
///     .call()?;
///
/// let retry = report.status().as_retry().expect("a retry was requested");
/// assert_eq!(report.next_offset().into_inner(), 7);
/// assert_eq!(retry.redelivery().attempt(), 2);
/// assert_eq!(retry.redelivery().payload(), b"event");
/// assert_eq!(retry.after(), Duration::from_secs(1));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[::ergonomics::builder]
pub fn process_batch<'a, H>(
    topic: &'a Topic,
    records: &'a [Delivery<'a>],
    #[builder(into)] from_offset: Offset,
    mut handler: H,
    #[builder(default)] options: ConsumerOptions,
) -> Result<BatchReport<'a>, ConsumerError>
where
    H: FnMut(&Delivery<'a>) -> Decision,
{
    records.validate_batch(from_offset, &options)?;

    let mut next_offset = from_offset;
    let mut handled = 0;
    let mut handled_bytes = 0;
    let mut dead_letters = Vec::new();
    let mut status = BatchStatus::Complete;
    let mut remaining = &records[records.len()..];

    for (index, delivery) in records.iter().enumerate() {
        if handled == options.max_records
            || delivery.payload.len() > options.max_bytes - handled_bytes
        {
            status = BatchStatus::Limited;
            remaining = &records[index..];
            break;
        }

        handled += 1;
        handled_bytes += delivery.payload.len();
        match handler(delivery) {
            Decision::Ack => {}
            Decision::Retry(reason) if delivery.attempt < options.max_attempts => {
                status = BatchStatus::Retry(Retry {
                    delivery: *delivery,
                    next_attempt: delivery.attempt + 1,
                    after: options.retry_delay,
                    reason,
                });
                remaining = &records[index..];
                break;
            }
            Decision::Retry(reason) => dead_letters.push(DeadLetter {
                delivery: *delivery,
                reason,
                attempts_exhausted: true,
            }),
            Decision::Reject(reason) => dead_letters.push(DeadLetter {
                delivery: *delivery,
                reason,
                attempts_exhausted: false,
            }),
        }
        // The preflight validated a representable successor for every input.
        next_offset = Offset(delivery.offset.0 + 1);
    }

    Ok(BatchReport {
        topic,
        next_offset,
        handled,
        handled_bytes,
        dead_letters,
        status,
        remaining,
    })
}
