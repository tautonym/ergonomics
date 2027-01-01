use core::future::Future;
use core::pin::Pin;
use core::task::{Context, Poll, Waker};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use super::{Event, PublishError, Receipt, Snapshot, TransportError};

#[derive(Default)]
struct State {
    started: usize,
    pending: BTreeMap<usize, Request>,
    delivered: usize,
    rejected: usize,
    cancelled: usize,
}

struct Request {
    completion: Option<Result<(), TransportError>>,
    waker: Waker,
}

pub(super) struct Transport(Rc<RefCell<State>>);

impl Transport {
    pub(super) fn controlled() -> (Self, Controller) {
        let state = Rc::new(RefCell::new(State::default()));
        (Self(Rc::clone(&state)), Controller(state))
    }

    pub(super) fn send(&self, event: Event) -> Delivery {
        Delivery {
            state: Rc::clone(&self.0),
            event: Some(event),
            request: None,
        }
    }
}

/// Resolve requests that have actually reached their first poll.
///
/// Requests are released in start order, skipping requests already released or
/// cancelled. Releasing stores the outcome and wakes once outside the internal
/// state borrow. It does not poll the future or update the producer's receipt.
pub struct Controller(Rc<RefCell<State>>);

impl Controller {
    /// Snapshot the current request accounting.
    pub fn snapshot(&self) -> Snapshot {
        let state = self.0.borrow();
        Snapshot {
            started: state.started,
            pending: state.pending.len(),
            delivered: state.delivered,
            rejected: state.rejected,
            cancelled: state.cancelled,
        }
    }

    /// Accept the earliest request awaiting release; return false if none exist.
    pub fn accept_next(&self) -> bool {
        self.release(Ok(())).is_ok()
    }

    /// Reject the earliest unreleased request, returning the error if none exist.
    ///
    /// On success, the error moves into that request and later into its
    /// `PublishError`. An unsuccessful call preserves the caller's error.
    pub fn reject_next(&self, error: TransportError) -> Result<(), TransportError> {
        match self.release(Err(error)) {
            Ok(()) => Ok(()),
            Err(Err(error)) => Err(error),
            Err(Ok(())) => unreachable!("rejection always carries an error"),
        }
    }

    fn release(
        &self,
        completion: Result<(), TransportError>,
    ) -> Result<(), Result<(), TransportError>> {
        let waker = {
            let mut state = self.0.borrow_mut();
            let Some(request) = state
                .pending
                .values_mut()
                .find(|request| request.completion.is_none())
            else {
                return Err(completion);
            };
            request.completion = Some(completion);
            request.waker.clone()
        };
        waker.wake();
        Ok(())
    }
}

pub(super) struct Delivery {
    state: Rc<RefCell<State>>,
    event: Option<Event>,
    request: Option<usize>,
}

impl Future for Delivery {
    type Output = Result<Receipt, PublishError>;

    fn poll(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Self::Output> {
        let delivery = self.get_mut();
        let mut state = delivery.state.borrow_mut();
        let Some(id) = delivery.request else {
            assert!(
                delivery.event.is_some(),
                "completed delivery was polled again"
            );
            state.started += 1;
            let id = state.started;
            state.pending.insert(
                id,
                Request {
                    completion: None,
                    waker: context.waker().clone(),
                },
            );
            delivery.request = Some(id);
            return Poll::Pending;
        };
        let request = state.pending.get_mut(&id).expect("registered delivery");
        let Some(completion) = request.completion.take() else {
            request.waker.clone_from(context.waker());
            return Poll::Pending;
        };
        state.pending.remove(&id);
        delivery.request = None;
        let event = delivery.event.take().expect("uncompleted event");
        Poll::Ready(match completion {
            Ok(()) => {
                state.delivered += 1;
                Ok(Receipt {
                    event_id: event.id(),
                    payload_bytes: event.payload().len(),
                    attempt: id,
                })
            }
            Err(cause) => {
                state.rejected += 1;
                Err(PublishError { event, cause })
            }
        })
    }
}

impl Drop for Delivery {
    fn drop(&mut self) {
        if let Some(id) = self.request {
            let mut state = self.state.borrow_mut();
            if state.pending.remove(&id).is_some() {
                state.cancelled += 1;
            }
        }
    }
}
