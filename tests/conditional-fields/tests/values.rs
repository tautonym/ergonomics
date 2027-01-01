use ergonomics_conditional_fixture::values::{Count, Failure, Positive, Word, positive};

#[test]
fn selected_single_field_wrappers_convert_and_format() {
    let value = Count::from(9 as Word);
    assert_eq!(*value.as_ref(), 9);
    #[cfg(feature = "compression")]
    assert_eq!(value.to_string(), "wide=9");
    #[cfg(not(feature = "compression"))]
    assert_eq!(value.to_string(), "small=9");
    assert_eq!(value.into_inner(), 9);
}

#[test]
fn checked_selected_fields_preserve_recoverable_rejections() {
    let value = Positive::try_from(7 as Word).unwrap();
    assert_eq!(*value.as_ref(), 7);
    assert_eq!(value.to_string(), "7");
    assert_eq!(value.into_inner(), 7);
    let rejected = Positive::new(0).unwrap_err();
    assert_eq!(rejected.into_parts(), (0, "zero"));
    assert_eq!(positive(&2), Ok(()));
}

#[test]
fn error_templates_see_only_selected_named_payloads() {
    let value = Failure::Code {
        #[cfg(feature = "telemetry")]
        context: "worker",
        code: 5,
    };
    #[cfg(feature = "telemetry")]
    assert_eq!(value.to_string(), "code 5 in worker");
    #[cfg(not(feature = "telemetry"))]
    assert_eq!(value.to_string(), "code 5");
    #[cfg(feature = "telemetry")]
    assert_eq!(Failure::Metrics.to_string(), "metrics unavailable");
}

#[test]
fn conversions_and_error_sources_use_the_selected_tuple_position() {
    let cause = "invalid".parse::<u8>().unwrap_err();
    let expected = format!("parse: {cause}");
    let error = Failure::from(cause);
    assert_eq!(error.to_string(), expected);
    assert!(core::error::Error::source(&error).is_some());
}
