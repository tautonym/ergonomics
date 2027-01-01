#[derive(ergonomics::EnumCode)]
#[code(display, from_str)]
pub enum Generic<const N: usize = 4>
where
    [(); N]: Sized,
{
    #[code("ready", alias = "r")]
    Ready,
    #[code("closed")]
    Closed,
}

const READY_CODE: &str = Generic::<9>::Ready.as_str();
const GENERIC_CODES: &[&str] = Generic::<2>::CODES;

#[test]
fn const_methods_and_catalog_are_usable_in_constant_expressions() {
    assert_eq!(READY_CODE, "ready");
    assert_eq!(GENERIC_CODES, ["ready", "closed"]);
}

#[test]
fn const_parameters_defaults_and_original_where_clause_are_retained() {
    let defaulted: Generic = Generic::parse_code("r").unwrap();
    let sized: Generic<17> = "closed".parse().unwrap();
    assert_eq!(defaulted.as_str(), "ready");
    assert_eq!(sized.to_string(), "closed");
    assert_eq!(Generic::<17>::CODES, Generic::<4>::CODES);
}

#[test]
fn parse_error_has_no_unnecessary_enum_const_parameter() {
    fn parse<const N: usize>(input: &str) -> Result<Generic<N>, GenericParseError> {
        input.parse()
    }
    assert_eq!(parse::<12>("r").unwrap().as_str(), "ready");
    let error = match parse::<3>("missing") {
        Err(error) => error,
        Ok(_) => panic!("unexpected code"),
    };
    assert_eq!(error.to_string(), "unknown code for Generic");
}

mod generated_names {
    #![allow(non_upper_case_globals)]

    #[derive(ergonomics::EnumCode)]
    #[code(display, from_str)]
    pub enum Names<
        const input: usize,
        const formatter: usize,
        const __ergonomics_code_input: usize,
        const __ergonomics_code_formatter: usize,
        const __ergonomics_code_value: usize,
    > {
        #[code("some", alias = "s")]
        Some,
        #[code("none")]
        None,
        #[code("ok")]
        Ok,
        #[code("err")]
        Err,
    }
}

#[test]
fn generated_bindings_and_core_paths_do_not_capture_user_names() {
    type Selected = generated_names::Names<2, 3, 4, 5, 6>;
    for code in Selected::CODES {
        assert_eq!(Selected::parse_code(code).unwrap().as_str(), *code);
    }
    assert_eq!("s".parse::<Selected>().unwrap().to_string(), "some");
    assert!(Selected::parse_code("Some").is_none());
}

mod primitive_names {
    #[allow(non_camel_case_types)]
    pub struct r#str;

    #[derive(ergonomics::EnumCode)]
    #[code(display, from_str)]
    pub enum Mode {
        #[code("ready", alias = "r")]
        Ready,
    }
}

#[test]
fn an_authored_str_type_does_not_shadow_generated_primitive_string_types() {
    let _authored_type = primitive_names::r#str;
    let value: primitive_names::Mode = "r".parse().unwrap();
    assert_eq!(value.as_str(), "ready");
    assert_eq!(value.to_string(), "ready");
    assert_eq!(primitive_names::Mode::CODES, ["ready"]);
}

mod error_value_namespace {
    #![allow(non_upper_case_globals)]

    #[derive(ergonomics::EnumCode)]
    #[code(from_str)]
    pub enum Kind<const KindParseError: usize> {
        #[code("ready")]
        Ready,
    }
}

#[test]
fn a_const_parameter_cannot_capture_the_generated_parse_error_value() {
    use error_value_namespace::{Kind, KindParseError};
    let value: Kind<7> = "ready".parse().unwrap();
    assert_eq!(value.as_str(), "ready");
    assert_eq!(Kind::<7>::CODES, ["ready"]);
    let error: KindParseError = match "unknown".parse::<Kind<7>>() {
        Err(error) => error,
        Ok(_) => panic!("unknown input was accepted"),
    };
    assert_eq!(error.to_string(), "unknown code for Kind");
}
