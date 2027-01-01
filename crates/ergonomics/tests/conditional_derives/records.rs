#[derive(
    ergonomics::Builder,
    ergonomics::Default,
    ergonomics::Access,
    ergonomics::With,
    ergonomics::Patch,
    ergonomics::Validate,
)]
#[default(builder)]
#[validate(error = &'static str)]
pub struct Settings {
    #[cfg(test)]
    #[cfg_attr(
        all(),
        builder(default = 4),
        get(copy),
        with,
        patch,
        validate(positive)
    )]
    pub workers: u8,
    #[cfg_attr(all(), cfg_attr(all(), builder(default = 8), get(copy), patch))]
    pub capacity: u8,
    #[cfg(any())]
    #[builder(unknown_option)]
    pub discarded: u8,
}

pub fn positive(value: &u8) -> Result<(), &'static str> {
    if *value == 0 {
        Err("zero")
    } else {
        Ok(())
    }
}

#[test]
fn builder_and_shared_defaults_use_only_selected_fields() {
    let direct = Settings::default();
    let built = Settings::builder().workers(7).build();
    assert_eq!((direct.workers(), direct.capacity()), (4, 8));
    assert_eq!((built.workers(), built.capacity()), (7, 8));
}

#[test]
fn selected_helpers_survive_nested_cfg_attr_expansion() {
    let value = Settings::default().with_workers(9);
    let value = SettingsPatch::new().capacity(12).apply(value);
    assert_eq!((value.workers(), value.capacity()), (9, 12));
    assert_eq!(value.validate(), Ok(()));
}

#[test]
fn active_validation_still_checks_the_selected_value() {
    let value = Settings::default().with_workers(0);
    assert_eq!(value.validate(), Err("zero"));
    assert_eq!(positive(&3), Ok(()));
}

#[cfg_attr(all(), derive(ergonomics::Builder, ergonomics::Default))]
pub struct Empty {
    #[cfg(any())]
    pub removed: u8,
}

#[test]
fn a_conditionally_selected_derive_can_build_an_empty_selected_record() {
    let _: Empty = Empty::builder().build();
    let _: Empty = Empty::default();
}
