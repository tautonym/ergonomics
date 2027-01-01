use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

use super::{state::Shared, Phase};

pub(super) struct StoppedWait<'a> {
    pub(super) shared: &'a Shared,
    pub(super) slot: Option<usize>,
}

impl Future for StoppedWait<'_> {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        // Cloning and dropping a waker can run caller-supplied code.
        let replacement = cx.waker().clone();
        let shared = self.shared;
        let mut state = shared.state.lock().unwrap();
        if state.phase == Phase::Stopped {
            let previous = self.slot.take().and_then(|slot| state.waiters[slot].take());
            drop(state);
            drop(previous);
            return Poll::Ready(());
        }
        let slot = match self.slot {
            Some(slot) => slot,
            None => {
                let slot = state
                    .waiters
                    .iter()
                    .position(Option::is_none)
                    .unwrap_or(state.waiters.len());
                if slot == state.waiters.len() {
                    state.waiters.push(None);
                }
                self.slot = Some(slot);
                slot
            }
        };
        let previous = state.waiters[slot].replace(replacement);
        drop(state);
        drop(previous);
        Poll::Pending
    }
}

impl Drop for StoppedWait<'_> {
    fn drop(&mut self) {
        if let Some(slot) = self.slot {
            let previous = {
                let mut state = self.shared.state.lock().unwrap();
                state.cancelled = state.cancelled.saturating_add(1);
                state.waiters[slot].take()
            };
            drop(previous);
        }
    }
}
