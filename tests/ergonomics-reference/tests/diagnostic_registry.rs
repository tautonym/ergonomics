use ergonomics_reference::diagnostic_registry::{RegistrationError, Registry};
use std::fmt;

struct Handwritten<'a>(&'a Registry);

impl fmt::Debug for Handwritten<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (definitions, series, sealed) = self.0.counts();
        formatter
            .debug_struct("Registry")
            .field("definitions", &definitions)
            .field("series", &series)
            .field("sealed", &sealed)
            .finish()
    }
}

fn assert_parity(registry: &Registry) {
    assert_eq!(
        format!("{registry:?}"),
        format!("{:?}", Handwritten(registry))
    );
    assert_eq!(
        format!("{registry:#?}"),
        format!("{:#?}", Handwritten(registry))
    );
}

#[test]
fn tuple_wrapper_formats_a_named_snapshot_through_a_private_callback() {
    let registry = Registry::default();
    assert_parity(&registry);
    registry.register(3).unwrap();
    registry.register(5).unwrap();
    registry.seal();
    assert_eq!(
        format!("{registry:?}"),
        "Registry { definitions: 2, series: 8, sealed: true }",
    );
    assert_parity(&registry);
    assert_eq!(registry.counts(), (2, 8, true));
}

#[test]
fn shared_handles_observe_registration_and_sealing_without_formatting_effects() {
    let registry = Registry::default();
    let clone = registry.clone();
    clone.register(2).unwrap();
    let before = registry.counts();
    assert_parity(&registry);
    assert_eq!(registry.counts(), before);
    registry.seal();
    assert_eq!(clone.register(1), Err(RegistrationError::Sealed));
    assert_eq!(clone.counts(), (1, 2, true));
    assert_eq!(format!("{clone:?}"), format!("{registry:?}"));
}

#[test]
fn empty_or_oversized_registrations_preserve_diagnostics_and_state() {
    let registry = Registry::default();
    registry.register(4096).unwrap();
    let before = format!("{registry:?}");
    for (series, error) in [
        (0, RegistrationError::Empty),
        (1, RegistrationError::Capacity),
        (usize::MAX, RegistrationError::Capacity),
    ] {
        assert_eq!(registry.register(series), Err(error));
        assert_eq!(format!("{registry:?}"), before);
        assert_eq!(registry.counts(), (1, 4096, false));
    }
    assert_parity(&registry);
}

#[test]
fn definition_capacity_preserves_the_last_accepted_snapshot() {
    let registry = Registry::default();
    for _ in 0..128 {
        registry.register(1).unwrap();
    }
    assert_eq!(registry.register(1), Err(RegistrationError::Capacity));
    assert_eq!(registry.counts(), (128, 128, false));
    assert_parity(&registry);
}
