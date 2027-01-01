use ergonomics_reference::diagnostic_registry::{RegistrationError, Registry};

fn main() {
    let registry = Registry::default();
    registry.register(3).unwrap();
    registry.clone().register(5).unwrap();
    registry.seal();

    println!("{registry:#?}");
    assert_eq!(registry.counts(), (2, 8, true));
    assert_eq!(registry.register(1), Err(RegistrationError::Sealed));
    assert_eq!(
        format!("{registry:?}"),
        "Registry { definitions: 2, series: 8, sealed: true }",
    );
}
