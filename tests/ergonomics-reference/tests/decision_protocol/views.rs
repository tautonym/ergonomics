use super::*;

#[test]
fn acknowledgement_view_has_a_static_canonical_code_and_no_reason() {
    let decision = Decision::Ack;
    let view = decision_view(&decision);
    let code: &'static str = view.code().as_str();
    assert_eq!(code, "ack");
    assert_eq!(view.code(), DecisionCode::Acknowledge);
    assert_eq!(view.reason(), None);
}

#[test]
fn payload_views_borrow_the_existing_reason_allocation_without_cloning() {
    for decision in [
        Decision::Retry(String::from(" retry exactly ")),
        Decision::Reject(String::from(" reject exactly ")),
    ] {
        let original = match &decision {
            Decision::Retry(reason) | Decision::Reject(reason) => reason,
            Decision::Ack => unreachable!(),
        };
        let view = decision_view(&decision);
        let reason = view.reason().unwrap();
        assert_eq!(reason, original);
        assert_eq!(reason.as_ptr(), original.as_ptr());
        assert_eq!(reason.len(), original.len());
    }
}

#[test]
fn alias_inputs_round_trip_through_canonical_output_and_exact_reason() {
    for (input, reason, canonical) in [
        ("accepted", None, "ack"),
        ("retry-later", Some(""), "retry"),
        ("dead-letter", Some("\t invalid \n"), "reject"),
    ] {
        let decision = decode_decision(input, reason).unwrap();
        let view = decision_view(&decision);
        assert_eq!(view.code().as_str(), canonical);
        assert_eq!(view.reason(), reason);
        assert_eq!(
            decode_decision(view.code().as_str(), view.reason()).unwrap(),
            decision
        );
    }
}
