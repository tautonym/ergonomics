use super::*;

#[test]
fn generated_direct_getters_preserve_the_original_by_value_signatures() {
    // Method-call syntax alone would silently auto-borrow a changed receiver.
    let original_io: fn(original::TransportTimeouts) -> original::TransportIoTimeouts =
        original::TransportTimeouts::io;
    let adapted_io: fn(adapted::TransportTimeouts) -> adapted::TransportIoTimeouts =
        adapted::TransportTimeouts::io;
    let original_runtime: fn(original::TransportTimeouts) -> original::TransportRuntimeTimeouts =
        original::TransportTimeouts::runtime;
    let adapted_runtime: fn(adapted::TransportTimeouts) -> adapted::TransportRuntimeTimeouts =
        adapted::TransportTimeouts::runtime;
    let before = original::TransportTimeouts::default();
    let after = adapted::TransportTimeouts::default();
    assert_eq!(original_io(before), before.io());
    assert_eq!(adapted_io(after), after.io());
    assert_eq!(original_runtime(before), before.runtime());
    assert_eq!(adapted_runtime(after), after.runtime());
    assert_eq!(original_values(before), adapted_values(after));

    let original_kind: fn(original::TransportTimeoutError) -> original::TimeoutKind =
        original::TransportTimeoutError::kind;
    let adapted_kind: fn(adapted::TransportTimeoutError) -> adapted::TimeoutKind =
        adapted::TransportTimeoutError::kind;
    let original_constraint: fn(original::TransportTimeoutError) -> original::TimeoutConstraint =
        original::TransportTimeoutError::constraint;
    let adapted_constraint: fn(adapted::TransportTimeoutError) -> adapted::TimeoutConstraint =
        adapted::TransportTimeoutError::constraint;
    let before = original::TransportRuntimeTimeouts::default()
        .with_configuration_reprobe(Duration::ZERO)
        .unwrap_err();
    let after = adapted::TransportRuntimeTimeouts::default()
        .with_configuration_reprobe(Duration::ZERO)
        .unwrap_err();
    assert_eq!(original_kind(before), before.kind());
    assert_eq!(adapted_kind(after), after.kind());
    assert_eq!(original_constraint(before), before.constraint());
    assert_eq!(adapted_constraint(after), after.constraint());
    assert_eq!(original_failure(before), adapted_failure(after));
}

#[test]
fn forwarded_nested_getters_preserve_all_eight_original_signatures() {
    // Exact function types catch a changed receiver that method calls could hide.
    let originals: [fn(original::TransportTimeouts) -> Duration; 8] = [
        original::TransportTimeouts::connect,
        original::TransportTimeouts::handshake,
        original::TransportTimeouts::read,
        original::TransportTimeouts::write,
        original::TransportTimeouts::redial,
        original::TransportTimeouts::configuration_reprobe,
        original::TransportTimeouts::poll,
        original::TransportTimeouts::shutdown_grace,
    ];
    let adapted: [fn(adapted::TransportTimeouts) -> Duration; 8] = [
        adapted::TransportTimeouts::connect,
        adapted::TransportTimeouts::handshake,
        adapted::TransportTimeouts::read,
        adapted::TransportTimeouts::write,
        adapted::TransportTimeouts::redial,
        adapted::TransportTimeouts::configuration_reprobe,
        adapted::TransportTimeouts::poll,
        adapted::TransportTimeouts::shutdown_grace,
    ];
    let before = original::TransportTimeouts::default();
    let after = adapted::TransportTimeouts::default();
    for (index, (original_getter, adapted_getter)) in originals.into_iter().zip(adapted).enumerate()
    {
        assert_eq!(original_getter(before), DEFAULT_VALUES[index]);
        assert_eq!(adapted_getter(after), DEFAULT_VALUES[index]);
    }
    // These existing const wrappers also instantiate every generated getter.
    assert_eq!(original_values(before), adapted_values(after));
}
