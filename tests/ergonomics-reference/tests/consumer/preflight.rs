//! Preflight scenarios.

use super::*;

#[test]
fn malformed_tail_metadata_is_rejected_before_effects_even_beyond_the_budget() {
    let topic = topic();
    let records = [delivery(10, b"first"), delivery(12, b"gap")];
    let calls = Cell::new(0);
    let error = process_batch_builder()
        .topic(&topic)
        .records(&records)
        .from_offset(10_u64)
        .options(ConsumerOptions::default().with_max_records(1))
        .handler(|_: &Delivery<'_>| {
            calls.set(calls.get() + 1);
            Decision::Ack
        })
        .call()
        .unwrap_err();
    assert_eq!(calls.get(), 0);
    assert_eq!(
        error,
        ConsumerError::OffsetMismatch {
            index: 1,
            expected: 11_u64.into(),
            actual: 12_u64.into(),
        }
    );
}

#[test]
fn initial_duplicate_and_backwards_offsets_are_rejected_without_handler_calls() {
    let topic = topic();
    for (offsets, expected_index) in [([9, 10], 0), ([10, 10], 1), ([10, 9], 1)] {
        let records = [delivery(offsets[0], b"a"), delivery(offsets[1], b"b")];
        let calls = Cell::new(0);
        let error = process_batch_builder()
            .topic(&topic)
            .records(&records)
            .from_offset(10_u64)
            .handler(|_: &Delivery<'_>| {
                calls.set(calls.get() + 1);
                Decision::Ack
            })
            .call()
            .unwrap_err();
        assert_eq!(calls.get(), 0);
        assert!(
            matches!(error, ConsumerError::OffsetMismatch { index, .. } if index == expected_index)
        );
    }
}

#[test]
fn invalid_options_are_rejected_before_any_handler_effect() {
    let topic = topic();
    let records = [delivery(0, b"record")];
    for (options, option) in [
        (
            ConsumerOptions::default().with_max_records(0),
            "max_records",
        ),
        (ConsumerOptions::default().with_max_bytes(0), "max_bytes"),
        (
            ConsumerOptions::default().with_max_attempts(0),
            "max_attempts",
        ),
    ] {
        let calls = Cell::new(0);
        let error = process_batch_builder()
            .topic(&topic)
            .records(&records)
            .from_offset(0_u64)
            .options(options)
            .handler(|_: &Delivery<'_>| {
                calls.set(calls.get() + 1);
                Decision::Ack
            })
            .call()
            .unwrap_err();
        assert_eq!(calls.get(), 0);
        assert_eq!(error, ConsumerError::ZeroOption { option });
    }
}

#[test]
fn a_delivery_beyond_the_attempt_policy_is_rejected_without_effects() {
    let topic = topic();
    let records = [
        delivery(0, b"valid"),
        Delivery::new(1_u64.into(), b"late", 4).unwrap(),
    ];
    let calls = Cell::new(0);
    let error = process_batch_builder()
        .topic(&topic)
        .records(&records)
        .from_offset(0_u64)
        .handler(|_: &Delivery<'_>| {
            calls.set(calls.get() + 1);
            Decision::Ack
        })
        .call()
        .unwrap_err();
    assert_eq!(calls.get(), 0);
    assert_eq!(
        error,
        ConsumerError::AttemptOutOfRange {
            offset: 1_u64.into(),
            attempt: 4,
            maximum: 3,
        }
    );
}

#[test]
fn checkpoint_overflow_is_rejected_before_even_the_earlier_handler() {
    let topic = topic();
    let records = [
        delivery(u64::MAX - 1, b"valid"),
        delivery(u64::MAX, b"overflow"),
    ];
    let calls = Cell::new(0);
    let error = process_batch_builder()
        .topic(&topic)
        .records(&records)
        .from_offset(u64::MAX - 1)
        .handler(|_: &Delivery<'_>| {
            calls.set(calls.get() + 1);
            Decision::Ack
        })
        .call()
        .unwrap_err();
    assert_eq!(calls.get(), 0);
    assert_eq!(
        error,
        ConsumerError::OffsetExhausted {
            offset: u64::MAX.into(),
        }
    );
}

#[test]
fn the_last_processable_offset_and_empty_terminal_batch_have_valid_checkpoints() {
    let topic = topic();
    let records = [delivery(u64::MAX - 1, b"last")];
    let report = process_batch_builder()
        .topic(&topic)
        .records(&records)
        .from_offset(u64::MAX - 1)
        .handler(|_: &Delivery<'_>| Decision::Ack)
        .call()
        .unwrap();
    assert_eq!(report.next_offset(), Offset::from(u64::MAX));
    assert!(report.status().is_complete());

    let empty = process_batch_builder()
        .topic(&topic)
        .records(&[])
        .from_offset(report.next_offset())
        .handler(|_: &Delivery<'_>| panic!("empty input must not call the handler"))
        .call()
        .unwrap();
    assert_eq!(empty.next_offset(), Offset::from(u64::MAX));
    assert_eq!((empty.handled(), empty.handled_bytes()), (0, 0));
    assert!(empty.status().is_complete());
}
