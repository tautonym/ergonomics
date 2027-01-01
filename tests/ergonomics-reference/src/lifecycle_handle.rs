//! Selected lifecycle operations stay readable while the state machine stays authored.
//!
//! ```
//! use ergonomics_reference::lifecycle_handle::{Lifecycle, Phase};
//!
//! let mut lifecycle = Lifecycle::new("worker");
//! let status = lifecycle.status();
//! assert_eq!(status.phase(), Phase::Starting);
//! lifecycle.mark_ready()?;
//! assert!(status.is_ready());
//! lifecycle.stop();
//! assert_eq!(status.phase(), Phase::Stopped);
//! # Ok::<(), ergonomics_reference::lifecycle_handle::Stopped>(())
//! ```

use std::sync::Arc;

mod state;
mod wait;
use state::Shared;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Starting,
    Ready,
    Stopped,
}

#[derive(Debug, PartialEq, Eq, ergonomics::Error)]
#[error("a stopped lifecycle cannot become ready")]
pub struct Stopped;

struct Controller {
    name: String,
    shared: Arc<Shared>,
}
impl Controller {
    fn name(&self) -> &str {
        &self.name
    }
    fn mark_ready(&mut self) -> Result<(), Stopped> {
        self.shared.mark_ready()
    }
    fn stop(&mut self) {
        self.shared.stop();
    }
}

pub struct Lifecycle {
    inner: Controller,
}
impl Lifecycle {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            inner: Controller {
                name: name.into(),
                shared: Arc::new(Shared::new()),
            },
        }
    }
    pub fn status(&self) -> LifecycleStatus {
        LifecycleStatus {
            shared: self.inner.shared.clone(),
        }
    }
}

#[ergonomics::delegate(to = inner)]
impl Lifecycle {
    pub fn name(&self) -> &str;
    pub fn mark_ready(&mut self) -> Result<(), Stopped>;
    pub fn stop(&mut self);
}

#[derive(Clone)]
pub struct LifecycleStatus {
    shared: Arc<Shared>,
}

#[ergonomics::delegate(to = shared)]
impl LifecycleStatus {
    pub fn phase(&self) -> Phase;
    #[delegate(method = ready)]
    pub fn is_ready(&self) -> bool;
    pub async fn stopped(&self);
    /// Number of currently registered local waiters.
    pub fn waiting(&self) -> usize;
    /// Pending waits dropped before their completion was observed.
    pub fn cancelled_waits(&self) -> usize;
}

#[cfg(test)]
#[path = "lifecycle_handle_tests.rs"]
mod tests;
