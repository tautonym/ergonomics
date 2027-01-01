#[derive(ergonomics::With)]
struct Named {
    #[with(name = r#type, validate_with_owner = __ergonomics_with_value, error = &'static str)]
    r#match: u8,
    #[with(validate_with_owner = __ergonomics_with_error, error = &'static str)]
    error: u8,
}

fn __ergonomics_with_value(owner: &Named, candidate: &u8) -> Result<(), &'static str> {
    if *candidate > owner.r#match {
        Ok(())
    } else {
        Err("not increasing")
    }
}

fn __ergonomics_with_error(owner: &Named, candidate: &u8) -> Result<(), &'static str> {
    if *candidate > owner.error {
        Ok(())
    } else {
        Err("not increasing")
    }
}

#[test]
fn raw_names_and_callback_paths_do_not_capture_generated_bindings() {
    let value = Named {
        r#match: 1,
        error: 1,
    }
    .r#type(3)
    .unwrap()
    .with_error(4)
    .unwrap();
    assert_eq!((value.r#match, value.error), (3, 4));
}

mod exposed {
    #[derive(ergonomics::With)]
    pub struct Public {
        #[with(name = try_with_count, validate_with_owner = Self::check, error = &'static str)]
        count: u8,
        maximum: u8,
    }

    impl Public {
        fn check(&self, candidate: &u8) -> Result<(), &'static str> {
            if *candidate <= self.maximum {
                Ok(())
            } else {
                Err("above maximum")
            }
        }
    }

    pub fn new() -> Public {
        Public {
            count: 1,
            maximum: 4,
        }
    }

    pub fn count(value: &Public) -> u8 {
        value.count
    }
}

#[test]
fn named_setters_share_the_public_owners_visibility() {
    let value = exposed::new().try_with_count(3).unwrap();
    assert_eq!(exposed::count(&value), 3);
}
