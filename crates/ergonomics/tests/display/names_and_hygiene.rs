use ergonomics::Display;

mod hygiene {
    #[allow(non_upper_case_globals)]
    pub const value: u16 = 999;
    #[allow(non_upper_case_globals)]
    pub const formatter: u16 = 998;

    #[derive(ergonomics::Display)]
    #[display("{type}:{value}:{formatter}")]
    pub struct Record<'a> {
        pub r#type: &'a str,
        pub value: u16,
        pub formatter: &'a str,
    }
}

#[test]
fn raw_identifiers_and_ordinary_module_constants_do_not_capture_generated_names() {
    let record = hygiene::Record {
        r#type: "event",
        value: 17,
        formatter: "json",
    };
    assert_eq!(record.to_string(), "event:17:json");
    assert_eq!((hygiene::value, hygiene::formatter), (999, 998));
}

#[derive(Display)]
#[display("café={café}; {name}")]
struct UnicodeFields<'a> {
    café: &'a str,
    name: &'a str,
}

#[test]
fn unicode_field_identifiers_are_valid_captures() {
    assert_eq!(
        UnicodeFields {
            café: "ouvert",
            name: "東京",
        }
        .to_string(),
        "café=ouvert; 東京"
    );
}
