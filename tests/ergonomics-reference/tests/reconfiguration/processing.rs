use super::*;
use std::cell::Cell;

#[test]
fn recovered_and_accepted_policies_drive_the_existing_consumer_budget() {
    let topic = topic();
    let records = [
        Delivery::new(10_u64.into(), b"a", 1).unwrap(),
        Delivery::new(11_u64.into(), b"b", 1).unwrap(),
        Delivery::new(12_u64.into(), b"c", 1).unwrap(),
    ];
    let rejection = ConsumerPolicyPatch::new()
        .max_records(8)
        .try_apply(policy(&topic))
        .unwrap_err();
    let (original, patch, _) = rejection.into_parts();
    let calls = Cell::new(0);
    let first = records
        .process_batch(
            original.topic(),
            Offset::from(10),
            |_| {
                calls.set(calls.get() + 1);
                Decision::Ack
            },
            original.consumer_options(),
        )
        .unwrap();
    assert_eq!(calls.get(), 2);
    assert_eq!(first.next_offset(), Offset::from(12));
    assert!(first.status().is_limited());
    assert!(std::ptr::eq(first.remaining(), &records[2..]));

    let accepted = patch.max_buffered_records(16).try_apply(original).unwrap();
    let resumed = first
        .remaining()
        .process_batch(
            accepted.topic(),
            first.next_offset(),
            |_| {
                calls.set(calls.get() + 1);
                Decision::Ack
            },
            accepted.consumer_options(),
        )
        .unwrap();
    assert_eq!(calls.get(), 3);
    assert_eq!(resumed.next_offset(), Offset::from(13));
    assert!(resumed.status().is_complete());
    assert!(resumed.remaining().is_empty());
}
