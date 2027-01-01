use super::*;

#[test]
fn dispatch_selects_the_registered_topic_and_original_payloads() {
    let billing = Topic::new("orders.created").unwrap();
    let audit = Topic::new("audit.events").unwrap();
    let mut registry = ConsumerRegistry::new();
    registry.register("billing", &billing).unwrap();
    registry.register("audit", &audit).unwrap();
    let payload = b"original-event";
    let records = [Delivery::builder()
        .offset(7_u64)
        .payload(payload)
        .build()
        .unwrap()];
    let mut calls = 0;
    let report = registry
        .process(
            "  AUDIT  ",
            &records,
            7_u64.into(),
            |delivery| {
                calls += 1;
                assert!(core::ptr::eq(delivery.payload().as_ptr(), payload.as_ptr()));
                Decision::Ack
            },
            ConsumerOptions::default(),
        )
        .unwrap();
    assert_eq!(calls, 1);
    assert!(core::ptr::eq(report.topic(), &audit));
    assert_eq!(report.next_offset().into_inner(), 8);
    assert_eq!(report.handled_bytes(), payload.len());
    assert!(report.status().is_complete());
}

#[test]
fn invalid_or_unknown_names_precede_input_preflight_and_handler_effects() {
    let topic = Topic::new("orders.created").unwrap();
    let mut registry = ConsumerRegistry::new();
    registry.register("billing", &topic).unwrap();
    let records = [Delivery::builder()
        .offset(99_u64)
        .payload(b"event")
        .build()
        .unwrap()];
    let mut calls = 0;
    for name in [" ", "unknown"] {
        let error = registry
            .process(
                name,
                &records,
                7_u64.into(),
                |_| {
                    calls += 1;
                    Decision::Ack
                },
                ConsumerOptions::default().with_max_records(0),
            )
            .unwrap_err();
        if name.trim().is_empty() {
            assert!(matches!(error, RegistryError::InvalidName(_)));
        } else {
            assert!(matches!(error, RegistryError::UnknownName { .. }));
        }
    }
    assert_eq!(calls, 0);
    assert_eq!(registry.len(), 1);
}

#[test]
fn whole_batch_preflight_still_precedes_every_handler_call() {
    use std::error::Error;

    let topic = Topic::new("orders.created").unwrap();
    let mut registry = ConsumerRegistry::new();
    registry.register("billing", &topic).unwrap();
    let records = [
        Delivery::builder()
            .offset(7_u64)
            .payload(b"first")
            .build()
            .unwrap(),
        Delivery::builder()
            .offset(9_u64)
            .payload(b"gap")
            .build()
            .unwrap(),
    ];
    let mut calls = 0;
    let error = registry
        .process(
            "billing",
            &records,
            7_u64.into(),
            |_| {
                calls += 1;
                Decision::Ack
            },
            ConsumerOptions::default().with_max_records(1),
        )
        .unwrap_err();
    assert_eq!(calls, 0);
    let RegistryError::Consumer(stored) = &error else {
        panic!("expected existing consumer error");
    };
    assert_eq!(
        stored,
        &ConsumerError::OffsetMismatch {
            index: 1,
            expected: Offset::from(8),
            actual: Offset::from(9),
        }
    );
    let cause = error
        .source()
        .unwrap()
        .downcast_ref::<ConsumerError>()
        .unwrap();
    assert!(core::ptr::eq(cause, stored));
}

#[test]
fn caller_options_preserve_limited_batches_and_the_unprocessed_suffix() {
    let topic = Topic::new("orders.created").unwrap();
    let mut registry = ConsumerRegistry::new();
    registry.register("billing", &topic).unwrap();
    let records = [
        Delivery::builder()
            .offset(7_u64)
            .payload(b"first")
            .build()
            .unwrap(),
        Delivery::builder()
            .offset(8_u64)
            .payload(b"second")
            .build()
            .unwrap(),
    ];
    let report = registry
        .process(
            "BILLING",
            &records,
            7_u64.into(),
            |_| Decision::Ack,
            ConsumerOptions::default().with_max_records(1),
        )
        .unwrap();
    assert!(report.status().is_limited());
    assert_eq!(report.handled(), 1);
    assert_eq!(report.next_offset().into_inner(), 8);
    assert_eq!(report.remaining().len(), 1);
    assert!(core::ptr::eq(
        report.remaining().as_ptr(),
        records[1..].as_ptr()
    ));
}

#[test]
fn retry_still_stops_the_checkpoint_and_preserves_the_original_suffix() {
    let topic = Topic::new("orders.created").unwrap();
    let mut registry = ConsumerRegistry::new();
    registry.register("billing", &topic).unwrap();
    let records = [
        Delivery::builder()
            .offset(7_u64)
            .payload(b"first")
            .build()
            .unwrap(),
        Delivery::builder()
            .offset(8_u64)
            .payload(b"retry")
            .build()
            .unwrap(),
        Delivery::builder()
            .offset(9_u64)
            .payload(b"later")
            .build()
            .unwrap(),
    ];
    let mut calls = 0;
    let report = registry
        .process(
            "billing",
            &records,
            7_u64.into(),
            |_| {
                calls += 1;
                if calls == 1 {
                    Decision::Ack
                } else {
                    Decision::Retry(" busy ".into())
                }
            },
            ConsumerOptions::default(),
        )
        .unwrap();
    assert_eq!(calls, 2);
    assert_eq!(report.next_offset().into_inner(), 8);
    assert!(report.dead_letters().is_empty());
    assert!(core::ptr::eq(
        report.remaining().as_ptr(),
        records[1..].as_ptr()
    ));
    let retry = report.status().as_retry().unwrap();
    assert_eq!(retry.reason(), " busy ");
    assert_eq!(retry.redelivery().attempt(), 2);
    assert!(core::ptr::eq(
        retry.redelivery().payload(),
        records[1].payload()
    ));
}

#[test]
fn exhausted_retries_keep_dead_letters_for_the_callers_durability_work() {
    let topic = Topic::new("orders.created").unwrap();
    let mut registry = ConsumerRegistry::new();
    registry.register("billing", &topic).unwrap();
    let records = [Delivery::builder()
        .offset(7_u64)
        .attempt(2)
        .payload(b"failed")
        .build()
        .unwrap()];
    let report = registry
        .process(
            "BILLING",
            &records,
            7_u64.into(),
            |_| Decision::Retry(" retry reason ".into()),
            ConsumerOptions::default().with_max_attempts(2),
        )
        .unwrap();
    assert!(report.status().is_complete());
    assert_eq!(report.next_offset().into_inner(), 8);
    assert_eq!(report.dead_letters().len(), 1);
    let dead_letter = &report.dead_letters()[0];
    assert!(dead_letter.attempts_exhausted());
    assert_eq!(dead_letter.reason(), " retry reason ");
    assert!(core::ptr::eq(
        dead_letter.delivery().payload(),
        records[0].payload()
    ));
    assert_eq!(registry.len(), 1);
}

#[test]
fn report_can_outlive_the_registry_while_retaining_caller_owned_inputs() {
    let topic = Topic::new("orders.created").unwrap();
    let records = [Delivery::builder()
        .offset(7_u64)
        .payload(b"event")
        .build()
        .unwrap()];
    let report = {
        let mut registry = ConsumerRegistry::new();
        registry.register("billing", &topic).unwrap();
        registry
            .process(
                "billing",
                &records,
                7_u64.into(),
                |_| Decision::Reject("original reason".into()),
                ConsumerOptions::default(),
            )
            .unwrap()
    };
    assert!(core::ptr::eq(report.topic(), &topic));
    let dead_letter = &report.dead_letters()[0];
    assert!(!dead_letter.attempts_exhausted());
    assert!(core::ptr::eq(
        dead_letter.delivery().payload(),
        records[0].payload()
    ));
    assert_eq!(dead_letter.reason(), "original reason");
}
