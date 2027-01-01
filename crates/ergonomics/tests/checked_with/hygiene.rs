use ergonomics::With;

fn value(candidate: &u8) -> Result<(), &'static str> {
    if *candidate == 0 {
        Err("zero")
    } else {
        Ok(())
    }
}

fn error(candidate: &u8) -> Result<(), &'static str> {
    value(candidate)
}

#[derive(With)]
struct Named {
    #[with(name = r#type, validate = value, error = &'static str)]
    r#match: u8,
    #[with(validate = error, error = &'static str)]
    error: u8,
}

#[test]
fn bare_callback_paths_and_raw_names_do_not_capture_generated_bindings() {
    let value = Named {
        r#match: 1,
        error: 1,
    }
    .r#type(3)
    .unwrap();
    let value = value.with_error(4).unwrap();
    assert_eq!((value.r#match, value.error), (3, 4));
}

mod generics {
    #![allow(non_upper_case_globals)]
    use ergonomics::With;

    fn validate<const N: usize>(value: &[u8; N]) -> Result<(), &'static str> {
        if value.iter().all(|byte| *byte != 0) {
            Ok(())
        } else {
            Err("zero")
        }
    }

    #[derive(With)]
    struct Named<const value: usize, const value_0: usize, const error: usize> {
        #[with(validate = validate::<value>, error = &'static str)]
        bytes: [u8; value],
        rest: ([u8; value_0], [u8; error]),
    }

    #[test]
    fn input_and_error_bindings_do_not_shadow_const_generics() {
        let value = Named {
            bytes: [1; 2],
            rest: ([2; 3], [3; 4]),
        };
        let value = value.with_bytes([9; 2]).unwrap();
        assert_eq!(value.bytes, [9; 2]);
        assert_eq!(value.rest, ([2; 3], [3; 4]));
    }
}

mod constants {
    #![allow(non_upper_case_globals)]
    use ergonomics::With;

    const value: u8 = 7;
    const error: u8 = 9;

    fn check(candidate: &u8) -> Result<(), &'static str> {
        if *candidate == value {
            Ok(())
        } else {
            Err("invalid")
        }
    }

    #[derive(With)]
    struct Named {
        #[with(validate = check, error = &'static str)]
        byte: u8,
    }

    #[test]
    fn caller_constants_do_not_capture_generated_patterns() {
        let updated = Named { byte: 1 }.with_byte(value).unwrap();
        assert_eq!(updated.byte, value);
        assert!(matches!(updated.with_byte(error), Err("invalid")));
    }
}

mod public {
    #[derive(ergonomics::With)]
    pub struct Public {
        #[with(validate = check, error = &'static str)]
        count: u8,
    }
    fn check(value: &u8) -> Result<(), &'static str> {
        if *value == 0 {
            Err("zero")
        } else {
            Ok(())
        }
    }
    pub fn new() -> Public {
        Public { count: 1 }
    }
    pub fn count(value: &Public) -> u8 {
        value.count
    }
}

#[test]
fn methods_retain_the_public_owners_visibility() {
    let value = public::new().with_count(2).unwrap();
    assert_eq!(public::count(&value), 2);
}

mod reserved_stems {
    #![allow(non_upper_case_globals)]

    fn __ergonomics_with_value(value: &u8) -> Result<(), &'static str> {
        if *value == 0 {
            Err("zero")
        } else {
            Ok(())
        }
    }

    #[derive(ergonomics::With)]
    struct Named {
        #[with(validate = __ergonomics_with_value, error = &'static str)]
        byte: u8,
    }

    #[derive(ergonomics::With)]
    struct Generic<
        const __ergonomics_with_value: usize,
        const __ergonomics_with_value_0: usize,
        const __ergonomics_with_error: usize,
        const __ergonomics_with_error_0: usize,
    > {
        #[with(validate = self::__ergonomics_with_value, error = &'static str)]
        byte: u8,
        retained: (
            [u8; __ergonomics_with_value],
            [u8; __ergonomics_with_value_0],
            [u8; __ergonomics_with_error],
            [u8; __ergonomics_with_error_0],
        ),
    }

    #[test]
    fn callback_and_const_generics_can_occupy_generated_binding_stems() {
        let named = Named { byte: 1 }.with_byte(2).unwrap();
        assert_eq!(named.byte, 2);
        let generic = Generic {
            byte: 1,
            retained: ([1; 1], [2; 2], [3; 3], [4; 4]),
        };
        let generic = generic.with_byte(3).unwrap();
        assert_eq!(generic.byte, 3);
        assert_eq!(generic.retained, ([1; 1], [2; 2], [3; 3], [4; 4]));
        assert!(matches!(generic.with_byte(0), Err("zero")));
    }
}
