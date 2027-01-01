//! Retry scenarios.

use super::*;

#[test]
fn a_retry_keeps_the_checkpoint_at_the_failed_record_and_defers_the_suffix() {
    let topic = topic();
    let records = [
        delivery(10, b"accepted"),
        delivery(11, b"retry"),
        delivery(12, b"later"),
    ];
    let mut visited = Vec::new();
    let report = process_batch_builder()
        .topic(&topic)
        .records(&records)
        .from_offset(10_u64)
        .options(ConsumerOptions::default().with_retry_delay(Duration::from_secs(2)))
        .handler(|record: &Delivery<'_>| {
            visited.push(record.offset());
            if record.payload() == b"retry" {
                Decision::Retry("upstream busy".into())
            } else {
                Decision::Ack
            }
        })
        .call()
        .unwrap();

    assert_eq!(visited, [Offset::from(10), Offset::from(11)]);
    assert_eq!(report.next_offset(), Offset::from(11));
    assert_eq!((report.handled(), report.handled_bytes()), (2, 13));
    assert!(std::ptr::eq(report.remaining(), &records[1..]));
    assert!(report.dead_letters().is_empty());
    let retry = report.status().as_retry().unwrap();
    assert_eq!(retry.delivery().offset(), Offset::from(11));
    assert_eq!(retry.delivery().attempt(), 1);
    assert_eq!(retry.next_attempt(), 2);
    assert_eq!(retry.after(), Duration::from_secs(2));
    assert_eq!(retry.reason(), "upstream busy");
}

#[test]
fn explicit_redelivery_resumes_the_retained_suffix_without_copying_payloads() {
    let topic = topic();
    let bytes = Vec::from(b"retry");
    let records = [delivery(3, &bytes), delivery(4, b"later")];
    let first = process_batch_builder()
        .topic(&topic)
        .records(&records)
        .from_offset(3_u64)
        .handler(|_: &Delivery<'_>| Decision::Retry("busy".into()))
        .call()
        .unwrap();
    let redelivery = first.status().as_retry().unwrap().redelivery();
    assert_eq!(redelivery.attempt(), 2);
    assert_eq!(redelivery.payload().as_ptr(), bytes.as_ptr());
    assert_eq!(records[0].attempt(), 1);

    let resumed = [redelivery, first.remaining()[1]];
    let mut attempts = Vec::new();
    let second = process_batch_builder()
        .topic(&topic)
        .records(&resumed)
        .from_offset(first.next_offset())
        .handler(|record: &Delivery<'_>| {
            attempts.push(record.attempt());
            Decision::Ack
        })
        .call()
        .unwrap();
    assert_eq!(attempts, [2, 1]);
    assert_eq!(second.next_offset(), Offset::from(5));
    assert!(second.status().is_complete());
}

#[test]
fn rejects_and_exhausted_retries_return_original_payloads_for_durable_routing() {
    let topic = topic();
    let rejected = Vec::from(b"invalid");
    let exhausted = Vec::from(b"retry");
    let records = [
        delivery(0, &rejected),
        Delivery::builder()
            .offset(1_u64)
            .payload(&exhausted)
            .attempt(3)
            .build()
            .unwrap(),
        delivery(2, b"valid"),
    ];
    let mut visited = Vec::new();
    let report = process_batch_builder()
        .topic(&topic)
        .records(&records)
        .from_offset(0_u64)
        .handler(|record: &Delivery<'_>| {
            visited.push(record.offset());
            match record.payload() {
                b"invalid" => Decision::Reject("invalid format".into()),
                b"retry" => Decision::Retry("still busy".into()),
                _ => Decision::Ack,
            }
        })
        .call()
        .unwrap();

    assert_eq!(visited, [Offset::from(0), Offset::from(1), Offset::from(2)]);
    assert_eq!(report.next_offset(), Offset::from(3));
    assert!(report.status().is_complete());
    let outputs = report.into_dead_letters();
    assert_eq!(outputs.len(), 2);
    assert_eq!(outputs[0].delivery().payload().as_ptr(), rejected.as_ptr());
    assert_eq!(outputs[1].delivery().payload().as_ptr(), exhausted.as_ptr());
    assert_eq!(outputs[0].reason(), "invalid format");
    assert!(!outputs[0].attempts_exhausted());
    assert_eq!(outputs[1].reason(), "still busy");
    assert!(outputs[1].attempts_exhausted());
}

#[test]
fn attempt_arithmetic_handles_the_largest_configured_limit() {
    let topic = topic();
    let records = [Delivery::builder()
        .offset(0_u64)
        .payload(b"retry")
        .attempt(u32::MAX - 1)
        .build()
        .unwrap()];
    let options = ConsumerOptions::default().with_max_attempts(u32::MAX);
    let report = process_batch_builder()
        .topic(&topic)
        .records(&records)
        .from_offset(0_u64)
        .options(options.clone())
        .handler(|_: &Delivery<'_>| Decision::Retry("busy".into()))
        .call()
        .unwrap();
    let final_attempt = [report.status().as_retry().unwrap().redelivery()];
    assert_eq!(final_attempt[0].attempt(), u32::MAX);

    let final_report = process_batch_builder()
        .topic(&topic)
        .records(&final_attempt)
        .from_offset(0_u64)
        .options(options)
        .handler(|_: &Delivery<'_>| Decision::Retry("exhausted".into()))
        .call()
        .unwrap();
    assert!(final_report.status().is_complete());
    assert!(final_report.dead_letters()[0].attempts_exhausted());
    assert_eq!(final_report.next_offset(), Offset::from(1));
}
