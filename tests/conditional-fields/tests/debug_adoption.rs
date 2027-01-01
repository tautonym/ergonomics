use ergonomics_conditional_fixture::debug_adoption::{client, registry, switched};

#[test]
fn feature_gates_select_only_live_callbacks_and_reindex_tuple_fields() {
    let active = cfg!(feature = "telemetry");
    let expected = if cfg!(feature = "compression") {
        format!("Registry {{ active: {active}, bytes: 7 }}")
    } else {
        format!("Registry {{ active: {active} }}")
    };
    assert_eq!(format!("{:?}", registry()), expected);
}

#[test]
fn silent_telemetry_field_preserves_client_formatting() {
    assert_eq!(format!("{:?}", client()), "Client { limit: 3 }");
}

#[test]
fn selected_layout_controls_tuple_or_named_formatting() {
    let expected = if cfg!(feature = "compression") {
        "Switched { bytes: 7 }"
    } else {
        "Switched(7)"
    };
    assert_eq!(format!("{:?}", switched()), expected);
}
