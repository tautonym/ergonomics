#[derive(Debug, PartialEq, Eq, ergonomics::EnumCode)]
#[code(display, from_str)]
#[repr(i16)]
pub enum Acknowledgment {
    #[code("leader", alias = "1", alias = "primary")]
    Leader = 100,
    #[code("all", alias = "-1")]
    All = -20,
    #[code("none", alias = "0")]
    None = 7,
}

#[test]
fn canonical_codes_are_explicit_and_independent_of_discriminants() {
    assert_eq!(Acknowledgment::Leader.as_str(), "leader");
    assert_eq!(Acknowledgment::All.as_str(), "all");
    assert_eq!(Acknowledgment::None.as_str(), "none");
    assert_eq!(Acknowledgment::Leader as i16, 100);
    assert_eq!(Acknowledgment::All as i16, -20);
    assert!(Acknowledgment::parse_code("100").is_none());
    assert!(Acknowledgment::parse_code("Leader").is_none());
}

#[test]
fn aliases_parse_to_the_same_variant_and_emit_only_the_canonical_code() {
    for input in ["leader", "1", "primary"] {
        let value = Acknowledgment::parse_code(input).expect("accepted leader code");
        assert_eq!(value, Acknowledgment::Leader);
        assert_eq!(value.as_str(), "leader");
        assert_eq!(value.to_string(), "leader");
    }
    assert_eq!("-1".parse::<Acknowledgment>().unwrap(), Acknowledgment::All);
    assert_eq!("0".parse::<Acknowledgment>().unwrap(), Acknowledgment::None);
}

#[test]
fn canonical_catalog_is_static_ordered_and_does_not_include_aliases() {
    let codes: &'static [&'static str] = Acknowledgment::CODES;
    assert_eq!(codes, ["leader", "all", "none"]);
    for code in codes {
        assert_eq!(Acknowledgment::parse_code(code).unwrap().as_str(), *code);
    }
}

#[test]
fn matching_does_not_trim_fold_case_normalize_or_choose_a_default() {
    for unknown in [
        "", "LEADER", "Leader", " leader", "leader ", "leader\n", "2",
    ] {
        assert!(Acknowledgment::parse_code(unknown).is_none(), "{unknown:?}");
        assert!(unknown.parse::<Acknowledgment>().is_err(), "{unknown:?}");
    }
}

#[derive(ergonomics::EnumCode)]
pub enum ExactText {
    #[code("café", alias = "東京", alias = "e\u{301}")]
    International,
    #[code(" line\n", alias = "\0")]
    Whitespace,
}

#[test]
fn unicode_whitespace_and_nul_are_exact_authored_strings() {
    assert_eq!(ExactText::parse_code("東京").unwrap().as_str(), "café");
    assert_eq!(ExactText::parse_code("e\u{301}").unwrap().as_str(), "café");
    assert!(ExactText::parse_code("é").is_none());
    assert!(ExactText::parse_code("cafe\u{301}").is_none());
    assert_eq!(ExactText::parse_code("\0").unwrap().as_str(), " line\n");
    assert!(ExactText::parse_code("line").is_none());
    assert_eq!(ExactText::CODES, ["café", " line\n"]);
}

#[allow(non_camel_case_types)]
#[derive(ergonomics::EnumCode)]
pub enum RawNames {
    #[code("type", alias = "kind")]
    r#type,
    #[code("match")]
    r#match,
}

#[test]
fn raw_variant_identifiers_do_not_define_or_escape_their_codes() {
    assert_eq!(RawNames::r#type.as_str(), "type");
    assert_eq!(RawNames::parse_code("kind").unwrap().as_str(), "type");
    assert_eq!(RawNames::r#match.as_str(), "match");
    assert!(RawNames::parse_code("r#type").is_none());
    assert_eq!(RawNames::CODES, ["type", "match"]);
}

#[derive(ergonomics::EnumCode)]
pub enum One {
    #[code(r#"a "quoted" code"#, alias = r"a\b")]
    Only,
}

#[test]
fn single_variant_and_raw_string_literals_retain_their_content() {
    assert_eq!(
        One::parse_code(r"a\b").unwrap().as_str(),
        "a \"quoted\" code"
    );
    assert!(One::parse_code("other").is_none());
    assert_eq!(One::CODES, [r#"a "quoted" code"#]);
}
