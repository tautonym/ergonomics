use super::*;

#[test]
fn direct_and_named_construction_share_defaults_and_borrowed_identity() {
    let topic = topic();
    let direct = ConsumerPolicy::new(&topic, 64, 256, 65_536, 3, None).unwrap();
    let named = ConsumerPolicy::builder().topic(&topic).build().unwrap();
    assert_eq!(format!("{direct:?}"), format!("{named:?}"));
    assert!(std::ptr::eq(direct.topic(), &topic));
    assert!(std::ptr::eq(named.topic(), &topic));
    assert_eq!(named.max_buffered_records(), 256);
    assert!(named.label().is_none());
}

#[test]
fn all_construction_routes_share_validation_and_failure_order() {
    let topic = topic();
    for (records, buffered, bytes, attempts, label, expected) in [
        (0, 0, 0, 0, Some(" "), PolicyError::ZeroRecords),
        (
            2,
            1,
            0,
            0,
            Some(" "),
            PolicyError::BufferTooSmall {
                batch: 2,
                buffered: 1,
            },
        ),
        (2, 4, 0, 0, Some(" "), PolicyError::ZeroBytes),
        (2, 4, 32, 0, Some(" "), PolicyError::ZeroAttempts),
        (2, 4, 32, 3, Some(" \t"), PolicyError::BlankLabel),
    ] {
        let direct = ConsumerPolicy::new(
            &topic,
            records,
            buffered,
            bytes,
            attempts,
            label.map(str::to_owned),
        )
        .unwrap_err();
        let named = ConsumerPolicy::builder()
            .topic(&topic)
            .max_records(records)
            .max_buffered_records(buffered)
            .max_bytes(bytes)
            .max_attempts(attempts)
            .maybe_label(label.map(str::to_owned))
            .build()
            .unwrap_err();
        assert_eq!(direct, expected);
        assert_eq!(named, expected);
    }
}

#[test]
fn valid_labels_are_preserved_exactly_and_options_are_independent_inputs() {
    let topic = topic();
    let policy = ConsumerPolicy::builder()
        .topic(&topic)
        .label("  Primary  ")
        .build()
        .unwrap();
    assert_eq!(policy.label().as_deref(), Some("  Primary  "));
    let options = policy.consumer_options().with_max_records(1);
    assert_eq!(options.max_records(), 1);
    assert_eq!(policy.max_records(), 64);
    assert_eq!(options.max_bytes(), 65_536);
    assert_eq!(options.max_attempts(), 3);
}
