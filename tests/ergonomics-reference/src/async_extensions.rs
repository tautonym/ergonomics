//! Serial batch delivery as an async extension on an ordinary borrowed slice.
//!
//! Import [`BatchPublishExt`] to add `publish_batch` to `[Request]`. The group
//! uses the existing generic client, so transport futures, errors, byte limits,
//! and local non-`Send` operation retain their ordinary Rust contracts.
//!
//! A completed report separates acknowledged requests from the failed request
//! and unattempted suffix. Cancellation returns no report: earlier deliveries
//! remain completed, and the transport decides what dropping its current send
//! future means. Retaining the input slice does not make replaying it safe.

use crate::generic_delivery::{Client, Failure, Transport};

/// The completed prefix and exact remaining input after a serial batch attempt.
///
/// Receipts and transport errors move into the report without cloning. Only the
/// explicit receipt vector allocates here; the selected transport may perform
/// its own allocation. Borrowing the remaining requests does not copy payloads.
#[derive(Debug)]
pub struct BatchReport<'batch, Request, Receipt, Error> {
    /// Receipts in the same order as the successfully completed input prefix.
    pub completed: Vec<Receipt>,
    /// The failed request followed by unattempted requests, or an empty suffix.
    pub remaining: &'batch [Request],
    /// The first validation or transport failure; absent when all input succeeds.
    pub failure: Option<Failure<Error>>,
}

/// Serial async operations for foreign request slices.
#[ergonomics::extension(pub BatchPublishExt)]
impl<Request: AsRef<[u8]>> [Request] {
    /// Publish in order, stopping at the first failure and retaining its suffix.
    ///
    /// Creating this future only borrows its arguments. Polling begins delivery;
    /// each request must complete before the next request is inspected or sent.
    /// The future and report retain the caller's exact input slice. `Request`
    /// needs neither `Clone` nor `Debug`, and no `Send` bound is added.
    ///
    /// On a returned failure, the caller can explicitly retry `remaining`.
    /// Dropping a pending future returns no partial report and does not undo
    /// completed sends. Retry safety and remote delivery guarantees remain the
    /// caller's and transport's responsibility.
    async fn publish_batch<'batch, T: Transport + ?Sized, const MAX: usize>(
        &'batch self,
        client: &Client<'_, T, MAX>,
    ) -> BatchReport<'batch, Request, T::Receipt, T::Error>
    where
        Request: 'batch,
    {
        let mut completed = Vec::new();
        for (index, request) in self.iter().enumerate() {
            match client.publish(request).await {
                Ok(receipt) => completed.push(receipt),
                Err(error) => {
                    return BatchReport {
                        completed,
                        remaining: &self[index..],
                        failure: Some(error.into_parts().1),
                    };
                }
            }
        }
        BatchReport {
            completed,
            remaining: &self[self.len()..],
            failure: None,
        }
    }
}
