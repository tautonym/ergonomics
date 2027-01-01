use super::*;

type OriginalUpdate =
    fn(
        original::TransportRuntimeTimeouts,
        Duration,
    ) -> Result<original::TransportRuntimeTimeouts, original::TransportTimeoutError>;
type AdaptedUpdate =
    fn(
        adapted::TransportRuntimeTimeouts,
        Duration,
    ) -> Result<adapted::TransportRuntimeTimeouts, adapted::TransportTimeoutError>;

#[test]
fn checked_consuming_update_keeps_the_original_signature_and_validation() {
    let original: OriginalUpdate = original::TransportRuntimeTimeouts::with_configuration_reprobe;
    let direct: AdaptedUpdate = adapted::with_configuration_reprobe;
    let method: AdaptedUpdate = adapted::TransportRuntimeTimeouts::with_configuration_reprobe;
    let before = original::TransportRuntimeTimeouts::default();
    let after = adapted::TransportRuntimeTimeouts::default();
    for interval in [
        Duration::ZERO,
        Duration::from_nanos(1),
        Duration::from_secs(31),
        Duration::MAX,
    ] {
        let expected = original(before, interval)
            .map(original_runtime)
            .map_err(original_failure);
        for call in [direct, method] {
            let actual = call(after, interval)
                .map(adapted_runtime)
                .map_err(adapted_failure);
            assert_eq!(actual, expected, "interval: {interval:?}");
        }
        assert_eq!(original_runtime(before), adapted_runtime(after));
    }
}
