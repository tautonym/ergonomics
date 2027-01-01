use super::*;
use std::error::Error;

#[test]
fn unknown_code_wins_before_either_reason_shape_can_be_considered() {
    for reason in [None, Some(""), Some("busy")] {
        assert!(matches!(
            decode_decision("RETRY", reason),
            Err(DecisionDecodeError::UnknownCode { value: "RETRY", .. })
        ));
    }
}

#[test]
fn acknowledgement_requires_omission_even_for_an_empty_reason() {
    assert_eq!(decode_decision("accepted", None).unwrap(), Decision::Ack);
    for reason in ["", " ", "ignored"] {
        let failure = decode_decision("ack", Some(reason)).unwrap_err();
        assert!(matches!(
            failure,
            DecisionDecodeError::UnexpectedReason {
                code: DecisionCode::Acknowledge
            }
        ));
        assert!(failure.source().is_none());
        assert_eq!(failure.to_string(), "decision ack does not accept a reason");
    }
}

#[test]
fn retry_and_rejection_require_a_reason_and_report_the_canonical_tag() {
    for (input, tag) in [
        ("retry", DecisionCode::Retry),
        ("retry-later", DecisionCode::Retry),
        ("reject", DecisionCode::Reject),
        ("dead-letter", DecisionCode::Reject),
    ] {
        let failure = decode_decision(input, None).unwrap_err();
        assert!(matches!(
            failure, DecisionDecodeError::MissingReason { code } if code == tag
        ));
        assert!(failure.source().is_none());
        assert_eq!(
            failure.to_string(),
            format!("decision {tag} requires a reason")
        );
    }
}

#[test]
fn successful_payloads_own_exact_empty_whitespace_and_unicode_reason_bytes() {
    for text in ["", " \t\n", "  busy: α 🚀  "] {
        let reason = text.to_owned();
        for (input, retry) in [("retry-later", true), ("dead-letter", false)] {
            let decision = decode_decision(input, Some(&reason)).unwrap();
            let owned = if retry {
                decision.try_into_retry().unwrap()
            } else {
                decision.try_into_reject().unwrap()
            };
            assert_eq!(owned.as_bytes(), reason.as_bytes());
            if !reason.is_empty() {
                assert_ne!(owned.as_ptr(), reason.as_ptr());
            }
        }
    }
}
