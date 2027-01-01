#![deny(warnings)]
#![forbid(unsafe_code)]

mod configuration;
pub use configuration::{Limits, Plan, PlanError};

/// Plan the queue for the observed backlog using an ordinary application policy.
pub fn configure(endpoint: &str, backlog: usize) -> Result<Plan, PlanError> {
    let minimum_capacity = 32;
    Plan::builder()
        .endpoint(endpoint)
        .capacity(backlog.max(minimum_capacity))
        .label("replication")
        .build()
}

mod behavior;
