//! Borrowed queries over the consumer's completed dead-letter report.
//!
//! The ordinary function and generated method share one filter implementation.
//! Import [`DeadLetterQueryExt`] to select explicit rejections or exhausted
//! retries from a report's existing dead-letter slice. Every yielded entry is
//! borrowed from that slice, retaining its original reason and payload bytes.
//!
//! These queries inspect an already completed processing report. They do not
//! process its unresolved suffix, route failures, or persist its checkpoint.

use crate::consumer::{BatchReport, DeadLetter, Offset};

/// Borrow terminal failures at or after an inclusive logical offset.
///
/// Results retain the report's processing order and can also be consumed from
/// the back. The returned iterator borrows the report and its stored failures;
/// the input payloads may outlive that shorter report borrow. The direct
/// function remains available alongside `report.failures_from(from)`.
///
/// Filtering constructs an ordinary iterator adapter. The caller chooses
/// whether to inspect one entry, traverse backwards, or collect the results.
/// A pending retry and its unprocessed suffix are never terminal failures.
#[ergonomics::method]
pub fn failures_from<'view, 'payload>(
    report: &'view BatchReport<'payload>,
    from: Offset,
) -> impl DoubleEndedIterator<Item = &'view DeadLetter<'payload>> + 'view
where
    'payload: 'view,
{
    report
        .dead_letters()
        .iter()
        .filter(move |failure| failure.delivery().offset() >= from)
}

/// Borrowed selections on the consumer's ordinary dead-letter slices.
#[ergonomics::extension(pub DeadLetterQueryExt)]
impl<'payload> [DeadLetter<'payload>] {
    /// Select retry decisions whose configured attempt budget was exhausted.
    ///
    /// Selection uses the report's explicit classification, never the reason
    /// text. Entries remain in slice order and support reverse traversal.
    fn exhausted_retries<'view>(
        &'view self,
    ) -> impl DoubleEndedIterator<Item = &'view DeadLetter<'payload>> + 'view
    where
        'payload: 'view,
    {
        self.iter().filter(|failure| failure.attempts_exhausted())
    }

    /// Select explicit reject decisions, excluding exhausted retry decisions.
    ///
    /// The returned references identify the original entries, reasons, and
    /// payloads. Querying them does not advance the proposed checkpoint.
    fn explicit_rejections<'view>(
        &'view self,
    ) -> impl DoubleEndedIterator<Item = &'view DeadLetter<'payload>> + 'view
    where
        'payload: 'view,
    {
        self.iter().filter(|failure| !failure.attempts_exhausted())
    }
}
