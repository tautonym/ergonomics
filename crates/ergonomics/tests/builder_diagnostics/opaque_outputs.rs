use std::fmt::Display;

#[ergonomics::builder]
fn opaque_length<'a>(value: &'a str) -> Option<impl Display> {
    Some(value.len())
}

#[test]
fn an_owned_nested_opaque_function_result_can_outlive_its_required_input() {
    let length = {
        let value = String::from("owned result");
        opaque_length_builder().value(value.as_str()).call()
    };
    assert_eq!(length.expect("the function returns Some").to_string(), "12");
}

struct OpaqueChecked(usize);

#[ergonomics::builder]
impl<'a> OpaqueChecked {
    #[builder]
    fn new(value: &'a str, accepted: bool) -> Result<Self, impl Display> {
        if accepted {
            Ok(Self(value.len()))
        } else {
            Err(value.len())
        }
    }
}

#[test]
fn an_owned_opaque_constructor_error_can_outlive_its_required_input() {
    let failure = {
        let value = String::from("rejected");
        match OpaqueChecked::builder()
            .value(value.as_str())
            .accepted(false)
            .build()
        {
            Ok(_) => panic!("the constructor must reject this input"),
            Err(error) => error,
        }
    };
    assert_eq!(failure.to_string(), "8");

    let accepted = {
        let value = String::from("ready");
        match OpaqueChecked::builder()
            .accepted(true)
            .value(value.as_str())
            .build()
        {
            Ok(value) => value,
            Err(_) => panic!("the constructor must accept this input"),
        }
    };
    assert_eq!(accepted.0, 5);
}
