pub struct View {
    pub active: bool,
}
pub fn summarize(value: &bool) -> View {
    View { active: *value }
}

#[derive(ergonomics::Debug)]
#[debug(explicit, non_exhaustive)]
pub struct Conditional {
    #[cfg(any())]
    #[debug(summary = missing_callback, flatten(active))]
    pub missing: MissingType,
    #[cfg(test)]
    #[debug(summary = summarize, flatten(active))]
    pub source: bool,
    #[cfg(any())]
    #[debug(rename = "active", show)]
    pub collision: bool,
    #[cfg_attr(test, debug(show, rename = "attempts"))]
    pub count: u8,
}

#[test]
fn disabled_members_contribute_no_callbacks_bounds_or_name_collisions() {
    let value = Conditional {
        source: true,
        count: 3,
    };
    assert_eq!(
        format!("{value:?}"),
        "Conditional { active: true, attempts: 3, .. }"
    );
    assert!(summarize(&value.source).active);
    assert_eq!(value.count, 3);
}

#[derive(ergonomics::Debug)]
#[cfg_attr(test, debug(non_exhaustive))]
pub enum ConditionalEnum {
    Idle,
    #[cfg(any())]
    Disabled {
        missing: MissingType,
    },
    #[cfg(test)]
    Data {
        #[cfg_attr(test, debug(rename = "ready", show))]
        available: bool,
    },
}

#[test]
fn selected_payload_variant_keeps_nonexhaustive_enum_shape_valid() {
    assert_eq!(format!("{:?}", ConditionalEnum::Idle), "Idle");
    let value = ConditionalEnum::Data { available: true };
    assert_eq!(format!("{value:?}"), "Data { ready: true, .. }");
    assert!(matches!(value, ConditionalEnum::Data { available: true }));
}
