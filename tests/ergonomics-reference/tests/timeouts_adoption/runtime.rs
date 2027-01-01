use super::*;

fn compare(inputs: [Duration; 3]) -> Result<Values, Failure> {
    let before = original::TransportRuntimeTimeouts::new(inputs[0], inputs[1], inputs[2])
        .map(original_runtime)
        .map_err(original_failure);
    let direct = adapted::TransportRuntimeTimeouts::new(inputs[0], inputs[1], inputs[2])
        .map(adapted_runtime)
        .map_err(adapted_failure);
    let named = adapted::TransportRuntimeTimeouts::builder()
        .shutdown_grace(inputs[2])
        .poll(inputs[1])
        .redial(inputs[0])
        .build()
        .map(adapted_runtime)
        .map_err(adapted_failure);
    assert_eq!(before, direct, "direct inputs: {inputs:?}");
    assert_eq!(before, named, "named inputs: {inputs:?}");
    before
}

#[test]
fn runtime_bounds_keep_zero_validation_before_the_retry_ceiling() {
    let minimum = Duration::from_nanos(1);
    let ceiling = Duration::from_secs(30);
    for redial in [
        Duration::ZERO,
        minimum,
        Duration::new(29, 999_999_999),
        ceiling,
        Duration::new(30, 1),
        Duration::MAX,
    ] {
        for poll in [Duration::ZERO, minimum] {
            for grace in [Duration::ZERO, minimum] {
                if let Ok(values) = compare([redial, poll, grace]) {
                    assert_eq!(values[4..], [redial, Duration::from_secs(300), poll, grace]);
                }
            }
        }
    }

    for (inputs, kind, constraint, message) in [
        (
            [Duration::ZERO; 3],
            Kind::Redial,
            Constraint::NonZero,
            "transport redial timeout must be nonzero",
        ),
        (
            [Duration::MAX, Duration::ZERO, Duration::ZERO],
            Kind::Poll,
            Constraint::NonZero,
            "transport poll timeout must be nonzero",
        ),
        (
            [Duration::MAX, minimum, Duration::ZERO],
            Kind::ShutdownGrace,
            Constraint::NonZero,
            "transport shutdown grace timeout must be nonzero",
        ),
        (
            [Duration::new(30, 1), minimum, minimum],
            Kind::Redial,
            Constraint::Maximum(ceiling),
            "transport redial timeout must not exceed 30s",
        ),
    ] {
        let error = compare(inputs).unwrap_err();
        assert_eq!(error.kind, kind);
        assert_eq!(error.constraint, constraint);
        assert_eq!(error.message, message);
    }
    let values = compare([ceiling, Duration::MAX, Duration::MAX]).unwrap();
    assert_eq!(
        values[4..],
        [
            ceiling,
            Duration::from_secs(300),
            Duration::MAX,
            Duration::MAX
        ]
    );
}

#[test]
fn checked_reprobe_changes_only_the_selected_value_and_rejects_zero() {
    let before = original::TransportRuntimeTimeouts::new(
        Duration::from_millis(20),
        Duration::from_millis(5),
        Duration::from_millis(250),
    )
    .unwrap();
    let after = adapted::TransportRuntimeTimeouts::builder()
        .shutdown_grace(Duration::from_millis(250))
        .redial(Duration::from_millis(20))
        .poll(Duration::from_millis(5))
        .build()
        .unwrap();
    let unchanged = original_runtime(before);
    assert_eq!(adapted_runtime(after), unchanged);

    for interval in [
        Duration::ZERO,
        Duration::from_nanos(1),
        Duration::from_secs(31),
        Duration::MAX,
    ] {
        let original_result = before
            .with_configuration_reprobe(interval)
            .map(original_runtime)
            .map_err(original_failure);
        let adapted_result = after
            .with_configuration_reprobe(interval)
            .map(adapted_runtime)
            .map_err(adapted_failure);
        assert_eq!(original_result, adapted_result, "interval: {interval:?}");
        if interval.is_zero() {
            let error = adapted_result.unwrap_err();
            assert_eq!(error.kind, Kind::ConfigurationReprobe);
            assert_eq!(error.constraint, Constraint::NonZero);
            assert_eq!(
                error.message,
                "transport configuration reprobe timeout must be nonzero"
            );
        } else {
            let mut expected = unchanged;
            expected[5] = interval;
            assert_eq!(adapted_result.unwrap(), expected);
        }
        // These values remain reusable because replacement consumes a Copy input.
        assert_eq!(original_runtime(before), unchanged);
        assert_eq!(adapted_runtime(after), unchanged);
    }
}
