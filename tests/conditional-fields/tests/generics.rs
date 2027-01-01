use core::marker::PhantomData;
use ergonomics_conditional_fixture::generics::{Borrowed, Packet};
use ergonomics_conditional_fixture::traits::Opaque;

#[test]
fn selected_generic_parameters_are_retained_in_generated_impls() {
    let value = Packet {
        id: 5,
        #[cfg(feature = "telemetry")]
        label: "worker",
        #[cfg(feature = "compression")]
        bytes: [7_u8, 11],
        marker: PhantomData::<fn() -> Opaque>,
    };
    let copy = value.clone();
    assert_eq!(copy.id(), 5);
    #[cfg(feature = "telemetry")]
    assert_eq!(copy.label(), "worker");
    #[cfg(feature = "compression")]
    assert_eq!(copy.bytes(), &[7, 11]);
    assert!(format!("{copy:?}").contains("id: 5"));
}

#[test]
fn lifetime_parameters_can_be_removed_without_an_empty_generic_requirement() {
    #[cfg(feature = "telemetry")]
    let owned = String::from("borrowed");
    let value = Borrowed {
        #[cfg(feature = "telemetry")]
        selected: &owned,
        #[cfg(not(feature = "telemetry"))]
        selected: "static",
    };
    #[cfg(feature = "telemetry")]
    assert_eq!(value.selected(), "borrowed");
    #[cfg(not(feature = "telemetry"))]
    assert_eq!(value.selected(), "static");
}
