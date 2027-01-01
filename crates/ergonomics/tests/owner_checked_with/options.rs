#[derive(Debug, PartialEq, Eq)]
enum Failure {
    TooLong,
    Required,
}

#[derive(ergonomics::With)]
struct Labels {
    #[with(some, into, validate_with_owner = Self::check_label, error = Failure)]
    label: Option<String>,
    #[with(validate_with_owner = optional, error = Failure)]
    whole: Option<String>,
    maximum: usize,
    required: bool,
}

impl Labels {
    fn check_label(&self, candidate: &str) -> Result<(), Failure> {
        if candidate.len() > self.maximum {
            Err(Failure::TooLong)
        } else {
            Ok(())
        }
    }
}

fn optional(owner: &Labels, candidate: &Option<String>) -> Result<(), Failure> {
    if owner.required && candidate.is_none() {
        Err(Failure::Required)
    } else {
        Ok(())
    }
}

fn labels(required: bool) -> Labels {
    Labels {
        label: None,
        whole: Some(String::from("old")),
        maximum: 4,
        required,
    }
}

#[test]
fn some_validates_the_converted_inner_value_with_borrow_coercions() {
    let owner = labels(false).with_label("name").unwrap();
    assert_eq!(owner.label.as_deref(), Some("name"));
    assert_eq!(owner.whole.as_deref(), Some("old"));
    assert!(matches!(
        owner.with_label("too long"),
        Err(Failure::TooLong)
    ));
}

#[test]
fn whole_option_validation_can_use_owner_policy_to_accept_or_reject_none() {
    let cleared = labels(false).with_whole(None).unwrap();
    assert!(cleared.whole.is_none());
    assert!(matches!(
        labels(true).with_whole(None),
        Err(Failure::Required)
    ));
}

#[derive(ergonomics::With)]
struct Bytes {
    #[with(some, into, validate_with_owner = Self::check, error = Failure)]
    first: core::option::Option<u16>,
    #[with(some, validate_with_owner = Self::check, error = Failure)]
    second: std::option::Option<u16>,
    maximum: u16,
}

impl Bytes {
    fn check(&self, candidate: &u16) -> Result<(), Failure> {
        if *candidate <= self.maximum {
            Ok(())
        } else {
            Err(Failure::TooLong)
        }
    }
}

#[test]
fn qualified_options_keep_their_inner_input_contracts() {
    let value = Bytes {
        first: None,
        second: None,
        maximum: 10,
    }
    .with_first(7_u8)
    .unwrap()
    .with_second(9)
    .unwrap();
    assert_eq!((value.first, value.second), (Some(7), Some(9)));
}
