//! Shared registration state with a private, flattened diagnostic snapshot.

use std::sync::{Arc, Mutex};

/// A shared registry whose diagnostics expose counts and registration state.
#[derive(Clone, ergonomics::Debug, Default)]
#[debug(explicit)]
pub struct Registry(
    #[debug(summary = Self::summary, flatten(definitions, series, sealed))] Arc<Mutex<State>>,
);

#[derive(Default)]
struct State {
    definitions: usize,
    series: usize,
    sealed: bool,
}

struct Summary {
    definitions: usize,
    series: usize,
    sealed: bool,
}

/// A rejected registration leaves the registry unchanged.
#[derive(Debug, PartialEq, Eq)]
pub enum RegistrationError {
    /// Registration has finished.
    Sealed,
    /// A definition must contain at least one series.
    Empty,
    /// The bounded registry cannot hold another definition or its series.
    Capacity,
}

impl Registry {
    /// Register one definition with a nonzero number of series.
    pub fn register(&self, series: usize) -> Result<(), RegistrationError> {
        let mut state = self.0.lock().unwrap_or_else(|error| error.into_inner());
        if state.sealed {
            return Err(RegistrationError::Sealed);
        }
        if series == 0 {
            return Err(RegistrationError::Empty);
        }
        if state.definitions == 128 || series > 4096 - state.series {
            return Err(RegistrationError::Capacity);
        }
        state.definitions += 1;
        state.series += series;
        Ok(())
    }

    /// Finish registration for every clone of this handle.
    pub fn seal(&self) {
        self.0
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .sealed = true;
    }

    /// Read a consistent snapshot of definition count, series count, and sealing.
    pub fn counts(&self) -> (usize, usize, bool) {
        let state = self.0.lock().unwrap_or_else(|error| error.into_inner());
        (state.definitions, state.series, state.sealed)
    }

    // Used only by the derive. The guard is released before formatting the view.
    fn summary(shared: &Arc<Mutex<State>>) -> Summary {
        let state = shared.lock().unwrap_or_else(|error| error.into_inner());
        Summary {
            definitions: state.definitions,
            series: state.series,
            sealed: state.sealed,
        }
    }
}
