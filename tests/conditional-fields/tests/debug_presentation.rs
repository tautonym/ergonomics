use ergonomics_conditional_fixture::debug_presentation::{
    notifications, operation, redacted, silent,
};

#[test]
fn named_tuple_formatting_is_stable_when_flattened_fields_are_disabled() {
    let expected = if cfg!(feature = "compression") {
        "Notifications { queued: 7, .. }"
    } else {
        "Notifications { .. }"
    };
    assert_eq!(format!("{:?}", notifications()), expected);
}

#[test]
fn silently_hidden_or_empty_tuples_keep_the_native_named_finish() {
    assert_eq!(format!("{:?}", silent()), "Silent");
    assert_eq!(format!("{:#?}", silent()), "Silent");
}

#[test]
fn selected_type_and_field_policies_allow_display_forwarding() {
    let expected = if cfg!(feature = "telemetry") {
        "Operation { code: 4 }"
    } else {
        "private operation"
    };
    assert_eq!(format!("{:?}", operation()), expected);
}

#[test]
fn selected_unquoted_redaction_does_not_change_omitted_fields() {
    let expected = if cfg!(feature = "compression") {
        "Redacted { value: [hidden] }"
    } else {
        "Redacted { value: \"[hidden]\" }"
    };
    assert_eq!(format!("{:?}", redacted()), expected);
}
