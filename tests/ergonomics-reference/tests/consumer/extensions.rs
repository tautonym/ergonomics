//! Delivery-slice methods retain the direct and named processing contracts.

use super::*;
use ergonomics_reference::consumer::{BatchReport, DeliveryBatchExt};

fn decide(delivery: &Delivery<'_>) -> Decision {
    match delivery.payload() {
        b"busy" => Decision::Retry("busy".into()),
        b"invalid" => Decision::Reject("invalid".into()),
        _ => Decision::Ack,
    }
}

#[test]
fn slice_methods_share_receipts_with_direct_and_named_calls() {
    let topic = topic();
    let records = [
        delivery(20, b"ready"),
        delivery(21, b"busy"),
        delivery(22, b"invalid"),
    ];
    for options in [
        ConsumerOptions::default(),
        ConsumerOptions::default().with_max_records(1),
        ConsumerOptions::default().with_max_bytes(5),
        ConsumerOptions::default().with_max_attempts(1),
    ] {
        let direct =
            process_batch(&topic, &records, 20_u64.into(), decide, options.clone()).unwrap();
        let named = process_batch_builder()
            .topic(&topic)
            .records(&records)
            .from_offset(20_u64)
            .handler(decide)
            .options(options.clone())
            .call()
            .unwrap();
        let method = records
            .process_batch(&topic, 20_u64.into(), decide, options)
            .unwrap();

        // Older scenarios independently assert the policy. This compares every
        // public receipt field across the three entry points for these cases.
        assert_eq!(format!("{direct:?}"), format!("{method:?}"));
        assert_eq!(format!("{named:?}"), format!("{method:?}"));
        assert!(std::ptr::eq(direct.remaining(), method.remaining()));
        assert!(std::ptr::eq(named.remaining(), method.remaining()));
    }
}

fn process_borrowed<'batch, 'payload>(
    topic: &'batch Topic,
    records: &'batch [Delivery<'payload>],
) -> BatchReport<'batch>
where
    'payload: 'batch,
{
    records
        .process_batch(
            topic,
            40_u64.into(),
            |_: &Delivery<'_>| Decision::Retry("retry".into()),
            ConsumerOptions::default(),
        )
        .unwrap()
}

#[test]
fn a_short_batch_borrow_preserves_the_original_payload_address() {
    let payload = b"caller-owned bytes".to_vec();
    let topic = topic();
    {
        let records = [delivery(40, &payload)];
        let report = process_borrowed(&topic, &records);
        let retry = report.status().as_retry().unwrap();
        assert_eq!(report.next_offset(), Offset::from(40));
        assert_eq!(retry.delivery().payload().as_ptr(), payload.as_ptr());
        assert_eq!(retry.redelivery().payload().as_ptr(), payload.as_ptr());
        assert!(std::ptr::eq(report.remaining(), records.as_slice()));
    }
    assert_eq!(payload, b"caller-owned bytes");
}

type Validate = for<'slice, 'options> fn(
    &'slice [Delivery<'static>],
    Offset,
    &'options ConsumerOptions,
) -> Result<(), ConsumerError>;

#[test]
fn the_reexported_trait_keeps_an_exact_shared_slice_receiver() {
    let validate: Validate = DeliveryBatchExt::validate_batch;
    let records = [delivery(7, b"event")];
    validate(&records, 7_u64.into(), &ConsumerOptions::default()).unwrap();
    DeliveryBatchExt::validate_batch(&records[..], 7_u64.into(), &ConsumerOptions::default())
        .unwrap();
}
