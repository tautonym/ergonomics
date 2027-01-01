#[derive(ergonomics::With)]
struct Selected {
    #[cfg(test)]
    #[cfg_attr(test, with(validate_with_owner = Self::check, error = &'static str))]
    value: u8,
    #[cfg(any())]
    #[with(validate_with_owner = missing_callback, error = MissingError)]
    removed: MissingType,
    maximum: u8,
}

impl Selected {
    fn check(&self, candidate: &u8) -> Result<(), &'static str> {
        if *candidate <= self.maximum {
            Ok(())
        } else {
            Err("above maximum")
        }
    }
}

#[test]
fn selected_fields_and_cfg_attr_helpers_keep_owner_validation() {
    let value = Selected {
        value: 1,
        maximum: 4,
    }
    .with_value(3)
    .unwrap();
    assert_eq!(value.value, 3);
    assert!(matches!(value.with_value(5), Err("above maximum")));
}
