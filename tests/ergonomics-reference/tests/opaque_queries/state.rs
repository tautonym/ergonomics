use std::cell::Cell;

use ergonomics_reference::consumer::{
    process_batch, ConsumerOptions, Decision, Delivery, Offset, Topic,
};
use ergonomics_reference::opaque_queries::DeadLetterQueryExt;

use super::support::{decide, offsets, records, report};

#[test]
fn inspection_keeps_pending_retry_suffix_and_proposed_checkpoint() {
    let topic: Topic = "audit.events".parse().unwrap();
    let records = records();
    let report = report(&topic, &records);
    let remaining = report.remaining();
    let handled_bytes = report.handled_bytes();

    assert_eq!(offsets(report.failures_from(42.into())), [42, 43]);
    assert_eq!(
        offsets(report.dead_letters().explicit_rejections()),
        [41, 43]
    );
    let retry = report.status().as_retry().unwrap();
    assert_eq!(retry.delivery().offset(), Offset::from(44));
    assert_eq!(retry.next_attempt(), 2);
    assert_eq!(report.next_offset(), Offset::from(44));
    assert_eq!(report.handled(), 5);
    assert_eq!(report.handled_bytes(), handled_bytes);
    assert!(std::ptr::eq(report.remaining(), remaining));
    assert!(std::ptr::eq(report.remaining(), &records[4..]));
}

#[test]
fn inspection_never_reinvokes_the_processing_handler() {
    let topic: Topic = "audit.events".parse().unwrap();
    let records = records();
    let calls = Cell::new(0);
    let report = process_batch(
        &topic,
        &records,
        40.into(),
        |delivery| {
            calls.set(calls.get() + 1);
            decide(delivery)
        },
        ConsumerOptions::default(),
    )
    .unwrap();

    assert_eq!(calls.get(), 5);
    assert_eq!(report.failures_from(0.into()).count(), 3);
    assert_eq!(report.dead_letters().exhausted_retries().count(), 1);
    assert_eq!(report.dead_letters().explicit_rejections().count(), 2);
    assert_eq!(calls.get(), 5);
}

#[test]
fn budget_limited_reports_expose_only_the_processed_prefix() {
    let topic: Topic = "audit.events".parse().unwrap();
    let records = records();
    let report = process_batch(
        &topic,
        &records,
        40.into(),
        decide,
        ConsumerOptions::default().with_max_records(3),
    )
    .unwrap();

    assert_eq!(offsets(report.failures_from(0.into())), [41, 42]);
    assert_eq!(offsets(report.dead_letters().explicit_rejections()), [41]);
    assert_eq!(report.next_offset(), 43.into());
    assert!(report.status().is_limited());
    assert!(std::ptr::eq(report.remaining(), &records[3..]));
}

#[test]
fn acknowledged_and_empty_batches_have_no_terminal_failures() {
    let topic: Topic = "audit.events".parse().unwrap();
    let records = [Delivery::new(7.into(), b"ack", 1).unwrap()];
    let report = process_batch(
        &topic,
        &records,
        7.into(),
        |_| Decision::Ack,
        ConsumerOptions::default(),
    )
    .unwrap();

    assert!(report.failures_from(0.into()).next().is_none());
    assert!(report.dead_letters().explicit_rejections().next().is_none());
    assert_eq!(report.next_offset(), 8.into());
    assert!(report.status().is_complete());

    let empty = process_batch(
        &topic,
        &[],
        7.into(),
        |_| panic!("an empty batch cannot invoke its handler"),
        ConsumerOptions::default(),
    )
    .unwrap();
    assert_eq!(empty.failures_from(0.into()).count(), 0);
    assert_eq!(empty.next_offset(), 7.into());
}
