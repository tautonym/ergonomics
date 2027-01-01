use ergonomics::With;

#[derive(Debug, PartialEq, Eq)]
enum Failure {
    Empty,
    Invalid,
}

fn text(value: &str) -> Result<(), Failure> {
    if value.is_empty() {
        Err(Failure::Empty)
    } else {
        Ok(())
    }
}

fn optional(value: &Option<String>) -> Result<(), Failure> {
    match value.as_deref() {
        Some("invalid") => Err(Failure::Invalid),
        _ => Ok(()),
    }
}

#[derive(With)]
struct Options {
    #[with(some, into, validate = text, error = Failure)]
    label: Option<String>,
    #[with(validate = optional, error = Failure)]
    whole: Option<String>,
}

#[test]
fn some_validates_converted_inner_value_with_normal_borrow_coercions() {
    let value = Options {
        label: None,
        whole: None,
    }
    .with_label("worker")
    .unwrap();
    assert_eq!(value.label.as_deref(), Some("worker"));
    assert!(value.whole.is_none());
    let result = value.with_label("");
    assert!(matches!(result, Err(Failure::Empty)));
}

#[test]
fn whole_option_validator_can_accept_none_and_reject_some() {
    let value = Options {
        label: None,
        whole: Some(String::from("old")),
    };
    let value = value.with_whole(None).unwrap();
    assert!(value.whole.is_none());
    assert!(matches!(
        value.with_whole(Some(String::from("invalid"))),
        Err(Failure::Invalid)
    ));
}

#[derive(With)]
struct Paths {
    #[with(some, validate = valid_byte, error = Failure)]
    core: core::option::Option<u8>,
    #[with(some, validate = valid_byte, error = Failure)]
    std: std::option::Option<u8>,
}

fn valid_byte(value: &u8) -> Result<(), Failure> {
    if *value == 0 {
        Err(Failure::Invalid)
    } else {
        Ok(())
    }
}

#[test]
fn qualified_option_paths_wrap_only_validated_values() {
    let value = Paths {
        core: None,
        std: None,
    };
    let value = value.with_core(7).unwrap().with_std(9).unwrap();
    assert_eq!((value.core, value.std), (Some(7), Some(9)));
}
