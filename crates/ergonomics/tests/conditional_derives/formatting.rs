#[derive(Debug, ergonomics::Validated, ergonomics::Value)]
#[validated(validate(positive), error = &'static str)]
#[value(as_ref, into_inner)]
pub struct Positive(#[cfg(any())] u8, #[cfg(test)] u8);

pub fn positive(value: &u8) -> Result<(), &'static str> {
    if *value == 0 {
        Err("zero")
    } else {
        Ok(())
    }
}

#[test]
fn checked_wrappers_validate_only_the_selected_inner_field() {
    let value = Positive::new(5).unwrap();
    assert_eq!(*value.as_ref(), 5);
    assert_eq!(value.into_inner(), 5);
    let rejected = Positive::new(0).unwrap_err();
    assert_eq!(*rejected.value(), 0);
    assert_eq!(*rejected.error(), "zero");
}

#[derive(Debug, ergonomics::Error)]
pub enum Failure {
    #[cfg(any())]
    #[error("{missing}")]
    Removed,
    #[cfg(test)]
    #[cfg_attr(all(), error("bad {code}"))]
    Code {
        #[cfg(any())]
        ignored: u8,
        #[cfg(test)]
        code: u8,
    },
    #[cfg(test)]
    #[error("parse: {0}")]
    Parse(
        #[cfg(any())] u8,
        #[cfg(test)]
        #[from]
        core::num::ParseIntError,
    ),
}

#[test]
fn error_formatting_sources_and_conversions_use_selected_payloads() {
    assert_eq!(Failure::Code { code: 5 }.to_string(), "bad 5");
    let parse = "invalid".parse::<u8>().unwrap_err();
    let expected = parse.to_string();
    let error = Failure::from(parse);
    assert_eq!(error.to_string(), format!("parse: {expected}"));
    assert!(core::error::Error::source(&error).is_some());
}
