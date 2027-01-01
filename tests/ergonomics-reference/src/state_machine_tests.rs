//! Revision-exhaustion behavior requiring private state construction.

use super::*;

#[test]
fn an_exhausted_revision_rejects_put_before_changing_any_state() {
    let mut state = StateMachine {
        revision: Revision(u64::MAX),
        entries: BTreeMap::new(),
    };
    let before = state.snapshot();
    let bytes = vec![1, 2, 3];
    let allocation = bytes.as_ptr();
    let command = Command::Put(
        Put::builder()
            .key(Key::new("orders/42").unwrap())
            .payload(Payload::new(bytes).unwrap())
            .build(),
    );
    let rejected = state.apply(command).unwrap_err();
    assert_eq!(rejected.reason(), &ApplyError::RevisionExhausted);
    assert_eq!(state.snapshot(), before);
    let bytes = rejected
        .into_command()
        .try_into_put()
        .unwrap()
        .into_payload()
        .into_inner();
    assert_eq!(bytes.as_ptr(), allocation);
}

#[test]
fn an_exhausted_revision_rejects_deletion_but_accepts_a_missing_noop() {
    let key = Key::new("orders/42").unwrap();
    let record = Record {
        revision: Revision(7),
        payload: Payload::new(vec![9]).unwrap(),
    };
    let mut state = StateMachine {
        revision: Revision(u64::MAX),
        entries: BTreeMap::from([(key.clone(), record)]),
    };
    let before = state.snapshot();
    let rejected = state
        .apply(Command::Delete(
            Delete::builder()
                .key(key)
                .condition(Condition::At(Revision(7)))
                .build(),
        ))
        .unwrap_err();
    assert_eq!(rejected.reason(), &ApplyError::RevisionExhausted);
    assert_eq!(state.snapshot(), before);
    let outcome = state
        .apply(Command::Delete(
            Delete::builder().key(Key::new("missing").unwrap()).build(),
        ))
        .unwrap();
    assert_eq!(outcome.as_unchanged(), Some(&Revision(u64::MAX)));
    assert_eq!(state.snapshot(), before);
}
