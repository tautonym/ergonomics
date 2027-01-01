//! Ordinary state-machine operations with generated inherent call forms.
//!
//! Each function remains independently callable. The generated method forwards
//! to that same implementation; validation and mutation stay in these bodies.

use super::{
    ApplyError, Change, Command, Key, Outcome, Record, Rejected, Revision, Snapshot, StateMachine,
};

/// Borrow an existing record without cloning its bytes.
#[ergonomics::method]
pub fn get<'state>(state: &'state StateMachine, key: &Key) -> Option<&'state Record> {
    state.entries.get(key)
}

/// Clone the current records and payload bytes into an independent snapshot.
#[ergonomics::method]
pub fn snapshot(state: &StateMachine) -> Snapshot {
    Snapshot {
        revision: state.revision,
        entries: state.entries.clone(),
    }
}

/// Apply one command after checking its condition and revision capacity.
///
/// A permitted missing delete is a no-op, even at the maximum revision.
/// Rejected commands are returned intact. This in-memory transition does not
/// perform persistence, consensus, or recovery; ordinary allocation failures
/// retain Rust's normal behavior.
#[ergonomics::method]
pub fn apply(state: &mut StateMachine, command: Command) -> Result<Outcome, Rejected> {
    let (key, expected) = match &command {
        Command::Put(request) => (&request.key, request.condition),
        Command::Delete(request) => (&request.key, request.condition),
    };
    let actual = state.entries.get(key).map(Record::revision);
    if !expected.accepts(actual) {
        return Err(Rejected {
            command,
            reason: ApplyError::Conflict { expected, actual },
        });
    }
    if command.is_delete() && actual.is_none() {
        return Ok(Outcome::Unchanged(state.revision));
    }
    let Some(next) = state.revision.0.checked_add(1) else {
        return Err(Rejected {
            command,
            reason: ApplyError::RevisionExhausted,
        });
    };
    let revision = Revision(next);
    let outcome = match command {
        Command::Put(request) => Outcome::Written(Change {
            revision,
            previous: state.entries.insert(
                request.key,
                Record {
                    revision,
                    payload: request.payload,
                },
            ),
        }),
        Command::Delete(request) => Outcome::Deleted(Change {
            revision,
            previous: state.entries.remove(&request.key),
        }),
    };
    state.revision = revision;
    Ok(outcome)
}
