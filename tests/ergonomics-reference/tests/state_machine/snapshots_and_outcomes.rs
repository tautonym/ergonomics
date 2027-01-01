//! Snapshots and outcomes scenarios.

use super::*;

#[test]
fn snapshots_retain_point_in_time_bytes_and_sorted_borrowed_views() {
    let mut state = StateMachine::default();
    state
        .apply(put("orders/9", b"nine", Condition::Any))
        .unwrap();
    state
        .apply(put("orders/2", b"two", Condition::Any))
        .unwrap();
    let snapshot = state.snapshot();
    assert_eq!(snapshot.revision(), Revision::from(2));
    let keys: Vec<_> = snapshot.iter().map(|(key, _)| key.as_ref()).collect();
    assert_eq!(keys, ["orders/2", "orders/9"]);
    let record = snapshot.get(&key("orders/9")).unwrap();
    assert!(std::ptr::eq(record, snapshot.iter().next_back().unwrap().1));

    state
        .apply(put("orders/9", b"changed", Condition::Any))
        .unwrap();
    state.apply(delete("orders/2", Condition::Any)).unwrap();
    assert_eq!(state.revision(), Revision::from(4));
    assert_eq!(snapshot.revision(), Revision::from(2));
    assert_eq!(snapshot.len(), 2);
    assert!(!snapshot.is_empty());
    assert_eq!(
        snapshot.get(&key("orders/9")).unwrap().payload().as_ref(),
        b"nine"
    );
    assert_eq!(
        snapshot.get(&key("orders/2")).unwrap().payload().as_ref(),
        b"two"
    );
    assert_eq!(snapshot.clone(), snapshot);
}

#[test]
fn a_failed_command_projection_preserves_the_payload_for_another_handler() {
    let bytes = vec![2, 4, 6];
    let allocation = bytes.as_ptr();
    let command = Command::Put(
        Put::builder()
            .key(key("orders/42"))
            .payload(Payload::new(bytes).unwrap())
            .build(),
    );
    let command = command.try_into_delete().unwrap_err();
    let mut state = StateMachine::default();
    state.apply(command).unwrap();
    assert_eq!(
        state
            .get(&key("orders/42"))
            .unwrap()
            .payload()
            .as_ref()
            .as_ptr(),
        allocation
    );
}

#[test]
fn a_rejection_exposes_its_typed_cause_and_readable_command_context() {
    let mut state = StateMachine::default();
    let rejected = state
        .apply(delete("orders/42", Condition::At(Revision::from(7))))
        .unwrap_err();
    let source = rejected
        .source()
        .unwrap()
        .downcast_ref::<ApplyError>()
        .unwrap();
    assert!(std::ptr::eq(source, rejected.reason()));
    assert_eq!(
        rejected.to_string(),
        "delete orders/42 if revision 7: expected revision 7, observed None",
    );
}

#[test]
fn replaying_the_same_commands_produces_the_same_outcomes_and_snapshot() {
    fn commands() -> Vec<Command> {
        vec![
            put("orders/42", b"pending", Condition::Absent),
            put("orders/43", b"pending", Condition::Absent),
            put("orders/42", b"shipped", Condition::At(Revision::from(1))),
            put(
                "orders/42",
                b"stale retry",
                Condition::At(Revision::from(1)),
            ),
            delete("orders/43", Condition::At(Revision::from(2))),
            delete("missing", Condition::Any),
        ]
    }

    let mut first = StateMachine::default();
    let mut second = StateMachine::default();
    for (a, b) in commands().into_iter().zip(commands()) {
        match (first.apply(a), second.apply(b)) {
            (Ok(a), Ok(b)) => {
                assert_eq!(std::mem::discriminant(&a), std::mem::discriminant(&b));
            }
            (Err(a), Err(b)) => assert_eq!(a.reason(), b.reason()),
            other => panic!("identical commands must have the same outcome: {other:?}"),
        }
        assert_eq!(first.snapshot(), second.snapshot());
    }
    assert_eq!(first.revision(), Revision::from(4));
    assert_eq!(first.len(), 1);
    assert!(matches!(
        first.apply(delete("missing", Condition::Any)),
        Ok(Outcome::Unchanged(_))
    ));
}
