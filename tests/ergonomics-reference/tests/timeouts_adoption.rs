#![deny(warnings)]
#![forbid(unsafe_code)]

use std::time::Duration;

use ergonomics_reference::adoption::timeouts::{adapted, original};

#[path = "timeouts_adoption/observations.rs"]
mod observations;
use observations::*;

#[path = "timeouts_adoption/contracts.rs"]
mod contracts;
#[path = "timeouts_adoption/defaults.rs"]
mod defaults;
#[path = "timeouts_adoption/io.rs"]
mod io;
#[path = "timeouts_adoption/runtime.rs"]
mod runtime;

#[path = "timeouts_adoption/methods.rs"]
mod methods;
#[path = "timeouts_adoption/receivers.rs"]
mod receivers;
