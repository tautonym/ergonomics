//! Duplicate parsing and final validation are owned by the reference workflow.

use ergonomics_reference::configuration_pairs::{apply_pairs, ConfigError, Limits};

#[test]
fn transient_invalid_states_are_accepted_only_after_the_combined_update() {
    let result = apply_pairs(Limits::default(), [("MIN", "30"), ("MAX", "40")]).unwrap();
    assert_eq!((result.minimum, result.maximum), (30, 40));
}

#[test]
fn duplicates_follow_input_order_and_invalid_earlier_values_are_not_discarded() {
    let result = apply_pairs(
        Limits::default(),
        [("MIN", "30"), ("MAX", "40"), ("MIN", "35")],
    )
    .unwrap();
    assert_eq!(result.minimum, 35);
    assert_eq!(
        apply_pairs(Limits::default(), [("MIN", "bad"), ("MIN", "12")]),
        Err(ConfigError::Number("MIN")),
    );
}

#[test]
fn unknown_keys_and_final_validation_failures_stay_distinct() {
    assert_eq!(
        apply_pairs(Limits::default(), [("min", "12")]),
        Err(ConfigError::Unknown("min".to_owned())),
    );
    assert_eq!(
        apply_pairs(Limits::default(), [("MIN", "21")]),
        Err(ConfigError::Order),
    );
}

#[test]
fn empty_optional_value_explicitly_clears_an_existing_setting() {
    let original = Limits {
        label: Some("worker".to_owned()),
        ..Limits::default()
    };
    let result = apply_pairs(original, [("LABEL", "")]).unwrap();
    assert_eq!(result.label, None);
    assert_eq!((result.minimum, result.maximum), (10, 20));
}
