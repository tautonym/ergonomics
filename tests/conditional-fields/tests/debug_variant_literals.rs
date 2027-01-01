use ergonomics_conditional_fixture::debug_variant_literals::{mode, native, notification, shape};

#[test]
fn literal_variants_keep_conditional_payloads_hidden_in_every_format() {
    let expected = if cfg!(feature = "compression") {
        "compressed([redacted])"
    } else {
        "Notification([redacted])"
    };
    assert_eq!(format!("{:?}", notification()), expected);
    assert_eq!(format!("{:#?}", notification()), expected);
}

#[test]
fn surviving_native_summary_fields_keep_their_policies() {
    let expected = if cfg!(feature = "telemetry") {
        "Native { code: 7, observed: 2 }"
    } else {
        "Native { code: 7 }"
    };
    assert_eq!(format!("{:?}", native()), expected);
}

#[test]
fn literal_and_native_field_policies_can_be_selected_together() {
    let expected = if cfg!(feature = "compression") {
        "opaque mode"
    } else {
        "Value(9)"
    };
    assert_eq!(format!("{:?}", mode()), expected);
}

#[test]
fn selected_shape_options_require_selected_native_variants() {
    let expected = if cfg!(feature = "telemetry") {
        "Native { .. }"
    } else {
        "opaque shape"
    };
    assert_eq!(format!("{:?}", shape()), expected);
}
