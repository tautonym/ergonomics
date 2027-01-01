use std::sync::Mutex;
use std::task::Waker;

use super::{wait::StoppedWait, Phase, Stopped};

pub(super) struct State {
    pub(super) phase: Phase,
    pub(super) waiters: Vec<Option<Waker>>,
    pub(super) cancelled: usize,
}

pub(super) struct Shared {
    pub(super) state: Mutex<State>,
}

impl Shared {
    pub(super) fn new() -> Self {
        Self {
            state: Mutex::new(State {
                phase: Phase::Starting,
                waiters: Vec::new(),
                cancelled: 0,
            }),
        }
    }

    pub(super) fn phase(&self) -> Phase {
        self.state.lock().unwrap().phase
    }

    pub(super) fn ready(&self) -> bool {
        self.phase() == Phase::Ready
    }

    pub(super) fn mark_ready(&self) -> Result<(), Stopped> {
        let mut state = self.state.lock().unwrap();
        if state.phase == Phase::Stopped {
            return Err(Stopped);
        }
        state.phase = Phase::Ready;
        Ok(())
    }

    pub(super) fn stop(&self) {
        let wakers = {
            let mut state = self.state.lock().unwrap();
            state.phase = Phase::Stopped;
            state
                .waiters
                .iter_mut()
                .filter_map(Option::take)
                .collect::<Vec<_>>()
        };
        for waker in wakers {
            waker.wake();
        }
    }

    pub(super) fn stopped(&self) -> StoppedWait<'_> {
        StoppedWait {
            shared: self,
            slot: None,
        }
    }

    pub(super) fn waiting(&self) -> usize {
        self.state.lock().unwrap().waiters.iter().flatten().count()
    }

    pub(super) fn cancelled_waits(&self) -> usize {
        self.state.lock().unwrap().cancelled
    }
}
