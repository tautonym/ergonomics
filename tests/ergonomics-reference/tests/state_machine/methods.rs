//! Direct operation functions and generated methods share one transition policy.

use super::*;
use ergonomics_reference::state_machine::{operations, Record, Rejected, Snapshot};

type Lookup = for<'state, 'key> fn(&'state StateMachine, &'key Key) -> Option<&'state Record>;
type Apply = fn(&mut StateMachine, Command) -> Result<Outcome, Rejected>;

#[test]
fn shared_views_preserve_exact_receivers_and_independent_key_lifetimes() {
    let direct: Lookup = operations::get;
    let method: Lookup = StateMachine::get;
    let direct_snapshot: fn(&StateMachine) -> Snapshot = operations::snapshot;
    let method_snapshot: fn(&StateMachine) -> Snapshot = StateMachine::snapshot;
    let mut state = StateMachine::default();
    state
        .apply(put("orders/42", b"pending", Condition::Absent))
        .unwrap();

    let direct_view = {
        let transient_key = key("orders/42");
        direct(&state, &transient_key).unwrap()
    };
    let method_view = {
        let transient_key = key("orders/42");
        method(&state, &transient_key).unwrap()
    };
    assert!(std::ptr::eq(direct_view, method_view));
    assert_eq!(direct_view.payload().as_ref(), b"pending");
    assert_eq!(direct_snapshot(&state), method_snapshot(&state));
}

fn commands() -> Vec<Command> {
    vec![
        put("orders/42", b"pending", Condition::Absent),
        put("orders/42", b"conflict", Condition::Absent),
        put("orders/42", b"shipped", Condition::At(Revision::from(1))),
        delete("orders/42", Condition::At(Revision::from(1))),
        delete("orders/42", Condition::At(Revision::from(2))),
        delete("orders/42", Condition::Any),
    ]
}

#[test]
fn both_mutating_call_forms_produce_the_same_outcomes_and_snapshots() {
    let direct: Apply = operations::apply;
    let method: Apply = StateMachine::apply;
    let mut from_function = StateMachine::default();
    let mut from_method = StateMachine::default();
    for (left, right) in commands().into_iter().zip(commands()) {
        let left = direct(&mut from_function, left);
        let right = method(&mut from_method, right);
        // Debug includes outcome kind, revision, previous record, or rejection
        // context. The existing scenario tests independently assert policy.
        assert_eq!(format!("{left:?}"), format!("{right:?}"));
        assert_eq!(from_function.snapshot(), from_method.snapshot());
    }
    assert!(from_function.is_empty());
    assert_eq!(from_function.revision(), Revision::from(3));
}

#[test]
fn rejected_commands_keep_the_original_allocation_in_both_call_forms() {
    let calls: [Apply; 2] = [operations::apply, StateMachine::apply];
    for apply in calls {
        let mut state = StateMachine::default();
        state
            .apply(put("orders/42", b"existing", Condition::Absent))
            .unwrap();
        let before = state.snapshot();
        let bytes = b"unchanged rejected payload".to_vec();
        let allocation = bytes.as_ptr();
        let command = Command::Put(
            Put::builder()
                .key(key("orders/42"))
                .payload(Payload::new(bytes).unwrap())
                .condition(Condition::Absent)
                .build(),
        );
        let error = apply(&mut state, command).unwrap_err();
        assert_eq!(state.snapshot(), before);
        let bytes = error
            .into_command()
            .try_into_put()
            .unwrap()
            .into_payload()
            .into_inner();
        assert_eq!(bytes.as_ptr(), allocation);
    }
}
