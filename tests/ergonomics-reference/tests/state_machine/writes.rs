//! Writes scenarios.

use super::*;

#[test]
fn omitted_conditions_allow_puts_and_identical_bytes_still_receive_a_new_revision() {
    let mut state = StateMachine::default();
    assert_eq!(state.revision(), Revision::from(0));
    assert!(state.is_empty());
    let first = Put::builder()
        .key(key("orders/42"))
        .payload(Payload::new(b"pending".to_vec()).unwrap())
        .build();
    assert!(first.condition().is_any());
    let outcome = state.apply(Command::Put(first)).unwrap();
    let change = outcome.try_into_written().unwrap();
    assert_eq!(change.revision(), Revision::from(1));
    assert!(change.previous().is_none());

    let outcome = state
        .apply(put("orders/42", b"pending", Condition::Any))
        .unwrap();
    let change = outcome.try_into_written().unwrap();
    assert_eq!(change.revision(), Revision::from(2));
    assert_eq!(
        change.previous().as_ref().unwrap().revision(),
        Revision::from(1)
    );
    assert_eq!(
        state.get(&key("orders/42")).unwrap().revision(),
        Revision::from(2)
    );
    assert_eq!(state.len(), 1);
}

#[test]
fn a_create_only_conflict_preserves_state_and_returns_the_same_owned_request() {
    let mut state = StateMachine::default();
    state
        .apply(put("orders/42", b"pending", Condition::Absent))
        .unwrap();
    let before = state.snapshot();
    let bytes = b"replacement".to_vec();
    let allocation = bytes.as_ptr();
    let command = Command::Put(
        Put::builder()
            .key(key("orders/42"))
            .payload(Payload::new(bytes).unwrap())
            .condition(Condition::Absent)
            .build(),
    );
    let rejected = state.apply(command).unwrap_err();
    assert_eq!(
        rejected.reason(),
        &ApplyError::Conflict {
            expected: Condition::Absent,
            actual: Some(Revision::from(1)),
        },
    );
    assert_eq!(state.snapshot(), before);
    let request = rejected.into_command().try_into_put().unwrap();
    assert_eq!(request.key(), &key("orders/42"));
    assert!(request.condition().is_absent());
    let bytes = request.into_payload().into_inner();
    assert_eq!(bytes.as_ptr(), allocation);
}

#[test]
fn compare_and_set_uses_the_entry_revision_and_rejects_stale_writes() {
    let mut state = StateMachine::default();
    state
        .apply(put("orders/42", b"pending", Condition::Absent))
        .unwrap();
    state
        .apply(put("orders/43", b"pending", Condition::Absent))
        .unwrap();
    assert_eq!(state.revision(), Revision::from(2));
    let outcome = state
        .apply(put(
            "orders/42",
            b"shipped",
            Condition::At(Revision::from(1)),
        ))
        .unwrap();
    assert_eq!(outcome.as_written().unwrap().revision(), Revision::from(3));

    let before = state.snapshot();
    let rejected = state
        .apply(put(
            "orders/42",
            b"cancelled",
            Condition::At(Revision::from(1)),
        ))
        .unwrap_err();
    assert_eq!(
        rejected.reason(),
        &ApplyError::Conflict {
            expected: Condition::At(Revision::from(1)),
            actual: Some(Revision::from(3)),
        },
    );
    assert_eq!(state.snapshot(), before);
    assert_eq!(
        state.get(&key("orders/43")).unwrap().revision(),
        Revision::from(2)
    );
}

#[test]
fn a_revision_condition_never_matches_an_absent_key_even_at_zero() {
    let mut state = StateMachine::default();
    let rejected = state
        .apply(put(
            "orders/42",
            b"pending",
            Condition::At(Revision::from(0)),
        ))
        .unwrap_err();
    assert_eq!(
        rejected.reason(),
        &ApplyError::Conflict {
            expected: Condition::At(Revision::from(0)),
            actual: None,
        },
    );
    assert!(state.is_empty());
    assert_eq!(state.revision(), Revision::from(0));
}
