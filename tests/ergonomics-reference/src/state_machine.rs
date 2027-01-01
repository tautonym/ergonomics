//! A deterministic, versioned key-value state machine.
//!
//! Checked values enter through request builders. An ordinary Rust transition
//! checks the condition and the next revision before mutating the map. A rejected
//! command retains its owned payload for inspection or retry.
//!
//! ```
//! use ergonomics_reference::state_machine::{Command, Condition, Key, Payload, Put, StateMachine};
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let key: Key = "orders/42".parse()?;
//! let mut state = StateMachine::default();
//! let created = state.apply(Command::Put(
//!     Put::builder()
//!         .key(key.clone())
//!         .payload(Payload::new(b"pending".to_vec())?)
//!         .condition(Condition::Absent)
//!         .build(),
//! ))?;
//! let version = created.as_written().expect("a put writes").revision();
//!
//! let updated = state.apply(Command::Put(
//!     Put::builder()
//!         .key(key.clone())
//!         .payload(Payload::new(b"shipped".to_vec())?)
//!         .condition(Condition::At(version))
//!         .build(),
//! ))?;
//! assert!(updated.is_written());
//! assert_eq!(state.get(&key).unwrap().payload().as_ref(), b"shipped");
//! # Ok(())
//! # }
//! ```
//!
//! Snapshots own their entries and payloads. They remain readable after later
//! commands change the live state. Iteration is ordered by the exact key bytes.
//!
//! ```
//! use ergonomics_reference::state_machine::{Command, Delete, Key, Payload, Put, StateMachine};
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let key: Key = "jobs/1".parse()?;
//! let mut state = StateMachine::default();
//! state.apply(Command::Put(
//!     Put::builder().key(key.clone()).payload(Payload::new(vec![7])?).build(),
//! ))?;
//! let snapshot = state.snapshot();
//! state.apply(Command::Delete(Delete::builder().key(key.clone()).build()))?;
//! assert!(state.get(&key).is_none());
//! assert_eq!(snapshot.get(&key).unwrap().payload().as_ref(), &[7]);
//! assert_eq!(snapshot.iter().next().unwrap().0, &key);
//! # Ok(())
//! # }
//! ```

use std::collections::BTreeMap;

use ergonomics::{
    Access, Clone, Copy, Default, Display, Eq, Error, Ord, PartialEq, PartialOrd, Value, Variants,
};

mod commands;
/// Shared reads and mutations with both function and method call forms.
pub mod operations;
mod values;

pub use commands::*;
pub use values::{Key, KeyError, Payload, PayloadError, MAX_KEY_BYTES, MAX_PAYLOAD_BYTES};

/// A state-machine revision. Zero denotes the initial empty state.
///
/// Every accepted put and every deletion of an existing key advances the global
/// revision once. An entry records the revision at which it was last written.
/// Converting a number creates a comparison token; it cannot set a machine's revision.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Value, Display)]
#[value(from, into_inner)]
#[display(transparent)]
pub struct Revision(u64);

/// An immutable value and the revision of its last successful write.
#[derive(Debug, Clone, PartialEq, Eq, Access)]
pub struct Record {
    /// Revision at which these bytes were written.
    #[get(copy)]
    revision: Revision,
    /// The owned, checked payload. Borrow to read; consume a removed record to reclaim it.
    #[get]
    #[into]
    payload: Payload,
}

/// A completed mutation, including any previous record removed from the live map.
#[derive(Debug, Access)]
pub struct Change {
    /// Global revision assigned to this successful mutation.
    #[get(copy)]
    revision: Revision,
    /// Previous record. Written may have None; Deleted always has Some.
    #[get]
    #[into]
    previous: Option<Record>,
}

/// The result of an accepted command.
#[derive(Debug, Variants)]
pub enum Outcome {
    /// A put committed, including replacements with identical bytes.
    #[variant(is, as_ref, try_into)]
    Written(Change),
    /// An existing key was removed.
    #[variant(is, as_ref, try_into)]
    Deleted(Change),
    /// A permitted deletion found no key. The enclosed global revision did not advance.
    #[variant(is, as_ref, try_into)]
    Unchanged(Revision),
}

/// The reason a command did not commit.
#[derive(Debug, PartialEq, Eq, Error)]
pub enum ApplyError {
    /// The condition did not match the entry observed before any mutation.
    #[error("expected {expected}, observed {actual:?}")]
    Conflict {
        /// Requested entry policy.
        expected: Condition,
        /// Current entry revision, or None if the key is absent.
        actual: Option<Revision>,
    },
    /// An actual mutation would exceed the u64 revision space.
    #[error("the revision counter is exhausted")]
    RevisionExhausted,
}

/// A rejection retaining the complete original command for inspection or retry.
///
/// The Error source is the same ApplyError exposed by reason. The live map and
/// global revision remain unchanged for both domain rejection variants.
#[derive(Debug, Error, Access)]
#[error("{command}: {reason}")]
pub struct Rejected {
    /// The unchanged owned request, including a put's payload allocation.
    #[get]
    #[into]
    command: Command,
    /// The concrete reason is also exposed through the standard Error source chain.
    #[get]
    #[source]
    reason: ApplyError,
}

/// An in-memory state machine with deterministic, ordered keys.
///
/// Default creates an empty map at revision zero. Only the apply operation mutates the state;
/// generated access exposes the revision by copy, never mutable fields.
#[derive(Debug, Default, Access)]
pub struct StateMachine {
    /// Global revision of the last actual mutation.
    #[get(copy)]
    revision: Revision,
    entries: BTreeMap<Key, Record>,
}

impl StateMachine {
    /// Number of live keys.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether there are no live keys.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// An immutable point-in-time copy of a state machine.
///
/// This value owns its payloads and can outlive the original machine. Creating
/// or cloning it copies the bytes; no background storage or sharing is implied.
#[derive(Debug, Clone, PartialEq, Eq, Access)]
pub struct Snapshot {
    /// Global revision captured with these entries.
    #[get(copy)]
    revision: Revision,
    entries: BTreeMap<Key, Record>,
}

impl Snapshot {
    /// Borrow a record from this snapshot.
    pub fn get(&self, key: &Key) -> Option<&Record> {
        self.entries.get(key)
    }

    /// Borrow entries in ascending, case-sensitive key order.
    pub fn iter(&self) -> impl DoubleEndedIterator<Item = (&Key, &Record)> + ExactSizeIterator {
        self.entries.iter()
    }

    /// Number of records captured by this snapshot.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether this snapshot has no records.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[cfg(test)]
#[path = "state_machine_tests.rs"]
mod tests;
