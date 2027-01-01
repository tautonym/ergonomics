use ergonomics_reference::consumer::{Decision, Delivery, DeliveryBatchExt, Topic};
use ergonomics_reference::reconfiguration::{ConsumerPolicy, ConsumerPolicyPatch, PolicyError};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let topic: Topic = "orders.created".parse()?;
    let policy = ConsumerPolicy::builder()
        .topic(&topic)
        .max_records(2)
        .max_buffered_records(4)
        .label("primary")
        .build()?;

    let rejection = ConsumerPolicyPatch::new()
        .max_records(8)
        .label("reconfigured")
        .try_apply(policy)
        .unwrap_err();
    assert_eq!(
        *rejection.error(),
        PolicyError::BufferTooSmall {
            batch: 8,
            buffered: 4
        }
    );
    println!(
        "rejected: {}; original batch limit is {}",
        rejection.error(),
        rejection.original().max_records()
    );

    let (original, patch, _) = rejection.into_parts();
    // This example explicitly discards recovered inputs if its fixed correction
    // is rejected. An application can instead keep handling the full rejection.
    let policy = patch
        .max_buffered_records(16)
        .try_apply(original)
        .map_err(|rejection| rejection.into_parts().2)?;
    assert_eq!(policy.label().as_deref(), Some("reconfigured"));
    let policy = ConsumerPolicyPatch::new()
        .clear_label()
        .try_apply(policy)
        .map_err(|rejection| rejection.into_parts().2)?;
    assert!(policy.label().is_none());

    let records = [
        Delivery::builder()
            .offset(10_u64)
            .payload(b"first")
            .build()?,
        Delivery::builder()
            .offset(11_u64)
            .payload(b"second")
            .build()?,
    ];
    let report = records.process_batch(
        policy.topic(),
        10_u64.into(),
        |_| Decision::Ack,
        policy.consumer_options(),
    )?;
    assert!(report.status().is_complete());
    println!(
        "{}: accepted batch limit {}, handled {}, next offset {}",
        policy.topic(),
        policy.max_records(),
        report.handled(),
        report.next_offset()
    );
    Ok(())
}
