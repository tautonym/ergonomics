//! Checked transition requests and their concurrency conditions.

use super::{Key, Payload, Revision};
use ergonomics::{Access, Builder, Clone, Copy, Default, Display, Eq, PartialEq, Variants};

/// A condition on the current entry for the command's key, not the global revision.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Display, Variants)]
pub enum Condition {
    /// Accept either a present or a missing entry.
    #[default]
    #[display("any version")]
    #[variant(is)]
    Any,
    /// Accept only a missing entry.
    #[display("absent")]
    #[variant(is)]
    Absent,
    /// Accept only an existing entry with exactly this revision.
    #[display("revision {0}")]
    #[variant(is, as_ref)]
    At(Revision),
}

impl Condition {
    pub(super) fn accepts(self, actual: Option<Revision>) -> bool {
        match self {
            Self::Any => true,
            Self::Absent => actual.is_none(),
            Self::At(expected) => actual == Some(expected),
        }
    }
}

/// A put request with checked inputs. Omitting condition chooses Condition::Any.
///
/// Replacing a value with identical bytes still counts as a write and receives
/// a new revision. There is no implicit content-based deduplication.
#[derive(Debug, Builder, Access, Display)]
#[display("put {key} if {condition}")]
pub struct Put {
    /// The exact logical key to write.
    #[get]
    pub(super) key: Key,
    /// Checked payload that moves into the state on success.
    #[get]
    #[into]
    pub(super) payload: Payload,
    /// Optional concurrency condition; its default policy belongs to Condition.
    #[builder(default)]
    #[get(copy)]
    pub(super) condition: Condition,
}

/// A deletion request. Missing keys are a no-op when the condition permits absence.
#[derive(Debug, Builder, Access, Display)]
#[display("delete {key} if {condition}")]
pub struct Delete {
    /// The exact logical key to delete.
    #[get]
    pub(super) key: Key,
    /// Optional concurrency condition; At never matches a missing key.
    #[builder(default)]
    #[get(copy)]
    pub(super) condition: Condition,
}

/// An owned transition input. A failed owned projection returns the intact command.
#[derive(Debug, Display, Variants)]
pub enum Command {
    /// Insert or replace a value.
    #[display("{0}")]
    #[variant(is, as_ref, try_into)]
    Put(Put),
    /// Remove a value if its condition permits the operation.
    #[display("{0}")]
    #[variant(is, as_ref, try_into)]
    Delete(Delete),
}
