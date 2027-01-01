use ergonomics_conditional_fixture::record_predicates::{Generic, Limits, Tuple};

#[test]
fn conditional_predicates_use_active_fields_and_helpers() {
    let value = Limits {
        base: 1,
        #[cfg(feature = "telemetry")]
        samples: 1,
        bytes: [0, 0],
    };
    #[cfg(feature = "compression")]
    assert_eq!(value.validate(), Err("bytes"));
    #[cfg(not(feature = "compression"))]
    assert_eq!(value.validate(), Ok(()));
}

#[cfg(feature = "telemetry")]
#[test]
fn selected_fields_preserve_validation_order() {
    let value = Limits {
        base: 1,
        samples: 0,
        bytes: [0, 0],
    };
    assert_eq!(value.validate(), Err("samples"));
}

#[test]
fn tuple_indices_follow_the_selected_layout() {
    #[cfg(feature = "telemetry")]
    let value = Tuple(1, 0);
    #[cfg(not(feature = "telemetry"))]
    let value = Tuple(0);
    assert_eq!(value.validate(), Err("tuple"));
}

#[test]
fn helper_names_do_not_shadow_owner_generics() {
    let value = Generic {
        payload: 7_u8,
        bytes: [1, 2],
    };
    assert_eq!(value.validate(), Ok(()));
    assert_eq!(value.payload, 7);
}
