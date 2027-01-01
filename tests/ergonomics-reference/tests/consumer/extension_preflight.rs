//! Public preflight remains an observation; every processing call validates again.

use super::*;
use ergonomics_reference::consumer::DeliveryBatchExt;

#[test]
fn preflight_and_processing_retain_failure_precedence_without_handler_effects() {
    let topic = topic();
    let invalid_attempt = || Delivery::new(1_u64.into(), b"event", 4).unwrap();
    let cases = [
        (
            vec![invalid_attempt()],
            Offset::from(0),
            ConsumerOptions::default()
                .with_max_records(0)
                .with_max_bytes(0),
            ConsumerError::ZeroOption {
                option: "max_records",
            },
        ),
        (
            vec![invalid_attempt()],
            Offset::from(0),
            ConsumerOptions::default(),
            ConsumerError::OffsetMismatch {
                index: 0,
                expected: 0_u64.into(),
                actual: 1_u64.into(),
            },
        ),
        (
            vec![Delivery::new(u64::MAX.into(), b"event", 4).unwrap()],
            Offset::from(u64::MAX),
            ConsumerOptions::default(),
            ConsumerError::AttemptOutOfRange {
                offset: u64::MAX.into(),
                attempt: 4,
                maximum: 3,
            },
        ),
        (
            vec![delivery(u64::MAX, b"event")],
            Offset::from(u64::MAX),
            ConsumerOptions::default(),
            ConsumerError::OffsetExhausted {
                offset: u64::MAX.into(),
            },
        ),
        (
            vec![delivery(10, b"first"), delivery(12, b"gap")],
            Offset::from(10),
            ConsumerOptions::default().with_max_records(1),
            ConsumerError::OffsetMismatch {
                index: 1,
                expected: 11_u64.into(),
                actual: 12_u64.into(),
            },
        ),
    ];
    for (records, offset, options, expected) in cases {
        assert_eq!(
            records.validate_batch(offset, &options).unwrap_err(),
            expected
        );
        let calls = Cell::new(0);
        let error = records
            .process_batch(
                &topic,
                offset,
                |_: &Delivery<'_>| {
                    calls.set(calls.get() + 1);
                    Decision::Ack
                },
                options,
            )
            .unwrap_err();
        assert_eq!(error, expected);
        assert_eq!(calls.get(), 0);
    }
}

#[test]
fn a_successful_preflight_does_not_bypass_later_option_validation() {
    let topic = topic();
    let records = [delivery(10, b"event")];
    let options = ConsumerOptions::default();
    records.validate_batch(10_u64.into(), &options).unwrap();
    let changed = options.with_max_bytes(0);
    let error = records
        .process_batch(
            &topic,
            10_u64.into(),
            |_: &Delivery<'_>| panic!("invalid options must stop before the handler"),
            changed,
        )
        .unwrap_err();
    assert_eq!(
        error,
        ConsumerError::ZeroOption {
            option: "max_bytes"
        }
    );
}

#[test]
fn an_empty_slice_keeps_the_terminal_checkpoint_through_both_operations() {
    let topic = topic();
    let records: [Delivery<'_>; 0] = [];
    records
        .validate_batch(u64::MAX.into(), &ConsumerOptions::default())
        .unwrap();
    let report = records
        .process_batch(
            &topic,
            u64::MAX.into(),
            |_: &Delivery<'_>| panic!("empty input has no handler calls"),
            ConsumerOptions::default(),
        )
        .unwrap();
    assert_eq!(report.next_offset(), Offset::from(u64::MAX));
    assert_eq!((report.handled(), report.handled_bytes()), (0, 0));
    assert!(report.status().is_complete());
}
