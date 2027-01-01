//! Deletes scenarios.

use super::*;

#[test]
fn deletion_returns_the_previous_owned_payload_and_advances_once() {
    let mut state = StateMachine::default();
    let bytes = b"pending".to_vec();
    let allocation = bytes.as_ptr();
    state
        .apply(Command::Put(
            Put::builder()
                .key(key("orders/42"))
                .payload(Payload::new(bytes).unwrap())
                .build(),
        ))
        .unwrap();
    let change = state
        .apply(delete("orders/42", Condition::At(Revision::from(1))))
        .unwrap()
        .try_into_deleted()
        .unwrap();
    assert_eq!(change.revision(), Revision::from(2));
    let record = change.into_previous().unwrap();
    assert_eq!(record.revision(), Revision::from(1));
    let bytes = record.into_payload().into_inner();
    assert_eq!(bytes.as_ptr(), allocation);
    assert!(state.is_empty());
    assert_eq!(state.revision(), Revision::from(2));
}

#[test]
fn a_disallowed_delete_keeps_the_entry_and_its_revision() {
    let mut state = StateMachine::default();
    state
        .apply(put("orders/42", b"pending", Condition::Any))
        .unwrap();
    let before = state.snapshot();
    let rejected = state
        .apply(delete("orders/42", Condition::Absent))
        .unwrap_err();
    assert!(matches!(rejected.reason(), ApplyError::Conflict { .. }));
    assert!(rejected.command().is_delete());
    assert_eq!(state.snapshot(), before);
}

#[test]
fn permitted_missing_deletes_are_noops_but_revision_conditions_reject() {
    let mut state = StateMachine::default();
    state
        .apply(put("orders/42", b"pending", Condition::Any))
        .unwrap();
    let before = state.snapshot();
    let defaulted = Delete::builder().key(key("missing")).build();
    assert!(defaulted.condition().is_any());
    let first = state.apply(Command::Delete(defaulted)).unwrap();
    assert_eq!(first.as_unchanged(), Some(&Revision::from(1)));
    let second = state.apply(delete("missing", Condition::Absent)).unwrap();
    assert_eq!(second.try_into_unchanged().unwrap(), Revision::from(1));
    assert!(state
        .apply(delete("missing", Condition::At(Revision::from(1))))
        .is_err());
    assert_eq!(state.snapshot(), before);
}

#[test]
fn empty_bytes_are_a_stored_value_not_an_implicit_delete() {
    let mut state = StateMachine::default();
    let outcome = state
        .apply(put("orders/42", &[], Condition::Absent))
        .unwrap();
    assert!(outcome.is_written());
    assert_eq!(state.len(), 1);
    assert!(state
        .get(&key("orders/42"))
        .unwrap()
        .payload()
        .as_ref()
        .is_empty());
}
