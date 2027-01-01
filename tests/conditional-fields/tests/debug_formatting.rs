use ergonomics_conditional_fixture::debug_formatting::{Shape, config, summarize};

#[test]
fn mutually_exclusive_renames_and_selected_summaries_follow_features() {
    let value = config();
    let trace = cfg!(feature = "telemetry");
    let expected = if cfg!(feature = "compression") {
        format!("Config {{ count: 2, ready: true, trace: {trace}, packed: 7, .. }}")
    } else {
        format!("Config {{ count: 2, ready: true, trace: {trace}, .. }}")
    };
    assert_eq!(format!("{value:?}"), expected);
    let view = summarize(&value.state);
    assert_eq!(view.count, 2);
    assert!(view.ready);
    assert_eq!(value.compression, 7);
    #[cfg(feature = "telemetry")]
    assert!(value.telemetry);
    #[cfg(not(feature = "telemetry"))]
    assert!(!value.fallback);
}

#[test]
fn nonexhaustive_type_policy_can_follow_the_selected_enum_shape() {
    assert_eq!(format!("{:?}", Shape::Unit), "Unit");
    #[cfg(feature = "compression")]
    {
        let value = Shape::Named { value: 4 };
        assert_eq!(format!("{value:?}"), "Named { count: 4, .. }");
        assert!(matches!(value, Shape::Named { value: 4 }));
    }
}
