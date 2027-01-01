#[allow(non_upper_case_globals)]
const value: &u8 = &7;
#[allow(non_upper_case_globals)]
const __ergonomics_access_value: &u8 = &9;

#[derive(ergonomics::Access)]
struct Optional<'a> {
    #[get(option_ref)]
    stored: Option<&'a u8>,
    #[get(option_deref)]
    viewed: Option<&'a u8>,
}

#[test]
fn caller_constants_cannot_capture_generated_pattern_bindings() {
    let owner = Optional {
        stored: Some(value),
        viewed: Some(__ergonomics_access_value),
    };
    assert!(core::ptr::eq(
        owner.stored().unwrap(),
        owner.stored.as_ref().unwrap()
    ));
    assert!(core::ptr::eq(
        owner.viewed().unwrap(),
        __ergonomics_access_value
    ));
}
