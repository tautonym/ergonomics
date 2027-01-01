use core::error::Error;
use core::str::FromStr;

#[derive(ergonomics::EnumCode)]
#[code(from_str)]
pub enum Mode {
    #[code("strict", alias = "required")]
    Strict,
    #[code("optional")]
    Optional,
}

#[test]
fn from_str_matches_the_lookup_and_reports_a_named_error() {
    assert_eq!(Mode::from_str("required").unwrap().as_str(), "strict");
    assert_eq!(Mode::from_str("optional").unwrap().as_str(), "optional");
    let error: ModeParseError = match Mode::from_str("typo") {
        Ok(_) => panic!("unknown input was accepted"),
        Err(error) => error,
    };
    assert_eq!(error.to_string(), "unknown code for Mode");
    assert_eq!(format!("{error:?}"), "ModeParseError");
    assert!(error.source().is_none());
    assert_eq!(Mode::CODES, ["strict", "optional"]);
}

#[test]
fn parse_error_is_zero_sized_and_does_not_borrow_the_input() {
    let error = {
        let input = String::from("not a mode");
        match Mode::from_str(&input) {
            Err(error) => error,
            Ok(_) => panic!("unknown input was accepted"),
        }
    };
    fn portable_error<E: Error + Send + Sync + 'static>(error: E) -> Box<dyn Error> {
        Box::new(error)
    }
    assert_eq!(core::mem::size_of::<ModeParseError>(), 0);
    assert_eq!(portable_error(error).to_string(), "unknown code for Mode");
}

#[derive(Debug, ergonomics::Error)]
pub enum ConfigError {
    #[error(transparent)]
    Mode(#[from] ModeParseError),
}

fn configured(input: &str) -> Result<Mode, ConfigError> {
    Ok(input.parse()?)
}

#[test]
fn generated_errors_compose_with_the_existing_error_derive() {
    assert_eq!(configured("required").unwrap().as_str(), "strict");
    let error = match configured("typo") {
        Err(error) => error,
        Ok(_) => panic!("unknown input was accepted"),
    };
    assert_eq!(error.to_string(), "unknown code for Mode");
    assert!(error.source().is_none());
}

#[test]
fn lookup_allows_callers_to_retain_the_original_unknown_input() {
    let input = String::from("STRICT ");
    let unknown = Mode::parse_code(&input).ok_or(input.as_str());
    assert_eq!(unknown.err(), Some("STRICT "));
    assert_eq!(input, "STRICT ");
}
