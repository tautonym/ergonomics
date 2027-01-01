use super::*;
use std::cell::Cell;

#[test]
fn decoded_aliases_drive_ack_retry_resume_and_exact_dead_letter_outputs() {
    let topic: Topic = "orders.created".parse().unwrap();
    let records = [
        Delivery::new(20_u64.into(), b"first", 1).unwrap(),
        Delivery::new(21_u64.into(), b"busy", 1).unwrap(),
        Delivery::new(22_u64.into(), b"invalid", 1).unwrap(),
    ];
    let decisions = [
        ("accepted", None),
        ("retry-later", Some(" upstream busy ")),
        ("dead-letter", Some(" invalid event ")),
    ]
    .into_iter()
    .map(|(code, reason)| decode_decision(code, reason))
    .collect::<Result<Vec<_>, _>>()
    .unwrap();
    let retry_reason = decision_view(&decisions[1]).reason().unwrap().as_ptr();
    let reject_reason = decision_view(&decisions[2]).reason().unwrap().as_ptr();
    let mut decisions = decisions.into_iter();
    let calls = Cell::new(0);
    let first = records
        .process_batch(
            &topic,
            Offset::from(20),
            |_| {
                calls.set(calls.get() + 1);
                decisions.next().expect("one decision per visited delivery")
            },
            ConsumerOptions::default(),
        )
        .unwrap();
    assert_eq!(calls.get(), 2);
    assert_eq!(first.handled(), 2);
    assert_eq!(first.next_offset(), Offset::from(21));
    assert!(std::ptr::eq(first.remaining(), &records[1..]));
    assert!(first.dead_letters().is_empty());
    let retry = first.status().as_retry().unwrap();
    assert_eq!(retry.reason(), " upstream busy ");
    assert_eq!(retry.reason().as_ptr(), retry_reason);
    assert_eq!(retry.redelivery().attempt(), 2);
    assert!(std::ptr::eq(
        retry.redelivery().payload(),
        records[1].payload()
    ));

    let resumed_records = [retry.redelivery(), records[2]];
    let mut resumed_decisions = [
        decode_decision("accepted", None).unwrap(),
        decisions
            .next()
            .expect("rejection was not consumed past retry"),
    ]
    .into_iter();
    assert!(decisions.next().is_none());
    let resumed = resumed_records
        .process_batch(
            &topic,
            first.next_offset(),
            |_| {
                calls.set(calls.get() + 1);
                resumed_decisions.next().expect("explicit resumed decision")
            },
            ConsumerOptions::default(),
        )
        .unwrap();
    assert_eq!(calls.get(), 4);
    assert_eq!(resumed.next_offset(), Offset::from(23));
    assert!(resumed.status().is_complete());
    assert!(resumed.remaining().is_empty());
    assert!(resumed_decisions.next().is_none());
    assert_eq!(resumed.dead_letters().len(), 1);
    let output = &resumed.dead_letters()[0];
    assert_eq!(output.reason(), " invalid event ");
    assert_eq!(output.reason().as_ptr(), reject_reason);
    assert_eq!(output.delivery().offset(), Offset::from(22));
    assert!(std::ptr::eq(
        output.delivery().payload(),
        records[2].payload()
    ));
    assert!(!output.attempts_exhausted());
}

#[test]
fn application_predecode_rejects_a_later_invalid_code_before_any_handler_call() {
    let topic: Topic = "orders.created".parse().unwrap();
    let records = [
        Delivery::new(40_u64.into(), b"first", 1).unwrap(),
        Delivery::new(41_u64.into(), b"second", 1).unwrap(),
    ];
    let calls = Cell::new(0);
    let result = (|| {
        let decoded = [("accepted", None), ("ACK", None)]
            .into_iter()
            .map(|(code, reason)| decode_decision(code, reason))
            .collect::<Result<Vec<_>, _>>()?;
        let mut decisions = decoded.into_iter();
        let report = records
            .process_batch(
                &topic,
                Offset::from(40),
                |_| {
                    calls.set(calls.get() + 1);
                    decisions.next().expect("validated decision")
                },
                ConsumerOptions::default(),
            )
            .unwrap();
        Ok::<_, DecisionDecodeError<'_>>(report)
    })();
    assert!(matches!(
        result,
        Err(DecisionDecodeError::UnknownCode { value: "ACK", .. })
    ));
    assert_eq!(calls.get(), 0);
    assert_eq!(records[0].offset(), Offset::from(40));
}

#[test]
fn decoded_retry_still_uses_the_existing_attempt_exhaustion_policy() {
    let topic: Topic = "orders.created".parse().unwrap();
    let records = [Delivery::new(9_u64.into(), b"payload", 3).unwrap()];
    let mut decisions =
        [decode_decision("retry-later", Some("\tstill busy\n")).unwrap()].into_iter();
    let report = records
        .process_batch(
            &topic,
            Offset::from(9),
            |_| decisions.next().expect("one decision"),
            ConsumerOptions::default(),
        )
        .unwrap();
    assert_eq!(report.handled(), 1);
    assert_eq!(report.next_offset(), Offset::from(10));
    assert!(report.status().is_complete());
    assert_eq!(report.dead_letters().len(), 1);
    let output = &report.dead_letters()[0];
    assert!(output.attempts_exhausted());
    assert_eq!(output.reason(), "\tstill busy\n");
    assert!(std::ptr::eq(
        output.delivery().payload(),
        records[0].payload()
    ));
}
