//! Budgets scenarios.

use super::*;

#[test]
fn default_batch_acknowledges_in_order_and_returns_the_next_offset() {
    let topic = topic();
    let records = [delivery(40, b"one"), delivery(41, b"two")];
    let mut visited = Vec::new();
    let report = process_batch_builder()
        .topic(&topic)
        .records(&records)
        .from_offset(40_u64)
        .handler(|record| {
            visited.push(record.offset());
            Decision::Ack
        })
        .call()
        .unwrap();

    assert_eq!(visited, [Offset::from(40), Offset::from(41)]);
    assert_eq!(report.next_offset(), Offset::from(42));
    assert_eq!((report.handled(), report.handled_bytes()), (2, 6));
    assert!(report.status().is_complete());
    assert!(report.dead_letters().is_empty());
    assert!(report.remaining().is_empty());
    assert!(std::ptr::eq(report.topic(), &topic));
}

#[test]
fn record_budget_stops_before_invoking_the_next_handler() {
    let topic = topic();
    let records = [delivery(10, b"one"), delivery(11, b"two")];
    let calls = Cell::new(0);
    let report = process_batch_builder()
        .topic(&topic)
        .records(&records)
        .from_offset(10_u64)
        .options(ConsumerOptions::default().with_max_records(1))
        .handler(|_: &Delivery<'_>| {
            calls.set(calls.get() + 1);
            Decision::Ack
        })
        .call()
        .unwrap();

    assert_eq!(calls.get(), 1);
    assert_eq!(report.next_offset(), Offset::from(11));
    assert!(report.status().is_limited());
    assert!(std::ptr::eq(report.remaining(), &records[1..]));
}

#[test]
fn byte_budget_allows_exact_fit_and_zero_length_payloads_without_overrunning() {
    let topic = topic();
    let records = [delivery(0, b"abc"), delivery(1, b""), delivery(2, b"x")];
    let mut visited = Vec::new();
    let report = process_batch_builder()
        .topic(&topic)
        .records(&records)
        .from_offset(0_u64)
        .options(ConsumerOptions::default().with_max_bytes(3))
        .handler(|record: &Delivery<'_>| {
            visited.push(record.offset());
            Decision::Ack
        })
        .call()
        .unwrap();

    assert_eq!(visited, [Offset::from(0), Offset::from(1)]);
    assert_eq!((report.handled(), report.handled_bytes()), (2, 3));
    assert_eq!(report.next_offset(), Offset::from(2));
    assert!(report.status().is_limited());
    assert_eq!(report.remaining()[0].payload(), b"x");
}

#[test]
fn an_oversized_first_record_makes_no_progress_and_retains_all_input() {
    let topic = topic();
    let records = [delivery(5, b"large"), delivery(6, b"x")];
    let calls = Cell::new(0);
    let report = process_batch_builder()
        .topic(&topic)
        .records(&records)
        .from_offset(5_u64)
        .options(ConsumerOptions::default().with_max_bytes(4))
        .handler(|_: &Delivery<'_>| {
            calls.set(calls.get() + 1);
            Decision::Ack
        })
        .call()
        .unwrap();

    assert_eq!(calls.get(), 0);
    assert_eq!((report.handled(), report.handled_bytes()), (0, 0));
    assert_eq!(report.next_offset(), Offset::from(5));
    assert!(report.status().is_limited());
    assert!(std::ptr::eq(report.remaining(), records.as_slice()));
}
