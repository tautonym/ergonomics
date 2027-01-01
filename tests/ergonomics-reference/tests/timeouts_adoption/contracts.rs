use super::*;

fn public_value<T: Copy + Clone + Eq + std::fmt::Debug + Send + Sync>() {}

#[test]
fn public_traits_and_const_capabilities_are_preserved() {
    public_value::<original::TransportIoTimeouts>();
    public_value::<adapted::TransportIoTimeouts>();
    public_value::<original::TransportRuntimeTimeouts>();
    public_value::<adapted::TransportRuntimeTimeouts>();
    public_value::<original::TransportTimeouts>();
    public_value::<adapted::TransportTimeouts>();
    public_value::<original::TimeoutKind>();
    public_value::<adapted::TimeoutKind>();
    public_value::<original::TimeoutConstraint>();
    public_value::<adapted::TimeoutConstraint>();
    public_value::<original::TransportTimeoutError>();
    public_value::<adapted::TransportTimeoutError>();

    let _: adapted::TransportIoTimeoutsBuilder = adapted::TransportIoTimeouts::builder();
    let _: adapted::TransportRuntimeTimeoutsBuilder = adapted::TransportRuntimeTimeouts::builder();
    let _: adapted::TransportTimeoutsBuilder = adapted::TransportTimeouts::builder();

    let before = original::TransportTimeouts::default();
    let after = adapted::TransportTimeouts::builder().build();
    assert_eq!(format!("{before:?}"), format!("{after:?}"));
    assert_eq!(original_values(before), adapted_values(after));
    // The observation functions themselves are const and call every preserved
    // aggregate const method, so a non-const replacement cannot compile.
    assert_eq!(original_values(before), DEFAULT_VALUES);
    assert_eq!(adapted_values(after), DEFAULT_VALUES);

    let before_error = original::TransportRuntimeTimeouts::default()
        .with_configuration_reprobe(Duration::ZERO)
        .unwrap_err();
    let after_error = adapted::TransportRuntimeTimeouts::default()
        .with_configuration_reprobe(Duration::ZERO)
        .unwrap_err();
    // Error observations likewise use const wrappers around kind/constraint.
    assert_eq!(original_failure(before_error), adapted_failure(after_error));
}
