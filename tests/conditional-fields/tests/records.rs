use ergonomics_conditional_fixture::records::{Empty, Limits, LimitsPatch, positive};

#[test]
fn shared_defaults_follow_the_selected_helper_attributes() {
    let direct = Limits::default();
    let built = Limits::builder().build();
    assert_eq!(direct.base(), built.base());
    #[cfg(feature = "compression")]
    assert_eq!(built.base(), 8);
    #[cfg(not(feature = "compression"))]
    assert_eq!(built.base(), 4);
    #[cfg(feature = "telemetry")]
    assert_eq!((direct.samples(), built.samples()), (12, 12));
    #[cfg(feature = "compression")]
    assert_eq!((direct.block(), built.block()), (16, 16));
}

#[test]
fn generated_methods_follow_selected_fields() {
    let builder = Limits::builder().base(2);
    #[cfg(feature = "telemetry")]
    let builder = builder.samples(3);
    #[cfg(feature = "compression")]
    let builder = builder.block(5);
    let value = builder.build().with_base(7);
    #[cfg(feature = "telemetry")]
    let value = value.with_samples(11);
    #[cfg(feature = "compression")]
    let value = value.with_block(13);
    let patch = LimitsPatch::new().base(17);
    #[cfg(feature = "telemetry")]
    let patch = patch.samples(19);
    #[cfg(feature = "compression")]
    let patch = patch.block(23);
    let value = patch.apply(value);
    assert_eq!(value.base(), 17);
    #[cfg(feature = "telemetry")]
    assert_eq!(value.samples(), 19);
    #[cfg(feature = "compression")]
    assert_eq!(value.block(), 23);
}

#[test]
fn selected_validation_preserves_the_authored_rule() {
    assert_eq!(Limits::default().validate(), Ok(()));
    assert_eq!(Limits::default().with_base(0).validate(), Err("zero"));
    assert_eq!(positive(&3), Ok(()));
}

#[test]
fn an_empty_selected_record_remains_constructible() {
    let _: Empty = Empty::builder().build();
    let _: Empty = Empty::default();
}
