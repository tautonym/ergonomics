use super::*;
use std::error::Error;

#[test]
fn canonical_catalog_preserves_declaration_order_and_excludes_aliases() {
    assert_eq!(DecisionCode::CODES, &["ack", "retry", "reject"]);
    let tags = [
        DecisionCode::Acknowledge,
        DecisionCode::Retry,
        DecisionCode::Reject,
    ];
    for (code, expected) in tags.into_iter().zip(DecisionCode::CODES) {
        assert_eq!(code.as_str(), *expected);
        assert_eq!(DecisionCode::parse_code(expected), Some(code));
        assert_eq!(expected.parse::<DecisionCode>().unwrap(), code);
    }
}

#[test]
fn aliases_parse_to_the_tag_and_display_only_the_canonical_code() {
    for (alias, tag, canonical) in [
        ("accepted", DecisionCode::Acknowledge, "ack"),
        ("retry-later", DecisionCode::Retry, "retry"),
        ("dead-letter", DecisionCode::Reject, "reject"),
    ] {
        let decoded: DecisionCode = alias.parse().unwrap();
        assert_eq!(decoded, tag);
        assert_eq!(decoded.as_str(), canonical);
        assert_eq!(decoded.to_string(), canonical);
        assert!(!DecisionCode::CODES.contains(&alias));
    }
}

#[test]
fn exact_input_policy_rejects_case_padding_empty_and_unknown_codes() {
    for input in [
        "",
        "ACK",
        "Ack",
        " ack",
        "ack ",
        "\tretry",
        "other",
        "accepted\n",
    ] {
        assert_eq!(DecisionCode::parse_code(input), None);
        assert!(input.parse::<DecisionCode>().is_err());
    }
}

#[test]
fn unknown_code_error_borrows_exact_input_and_preserves_its_concrete_source() {
    let input = String::from(" unknown\nα ");
    let failure = decode_decision(&input, Some("ignored")).unwrap_err();
    let DecisionDecodeError::UnknownCode { value, cause } = &failure else {
        panic!("unknown code must be rejected before reason validation")
    };
    assert_eq!(*value, input);
    assert_eq!(value.as_ptr(), input.as_ptr());
    assert_eq!(value.len(), input.len());
    let source = failure.source().unwrap();
    assert!(std::ptr::eq(
        source.downcast_ref::<DecisionCodeParseError>().unwrap(),
        cause,
    ));
    assert!(source.source().is_none());
    assert!(failure.to_string().contains("unknown decision code"));
}
