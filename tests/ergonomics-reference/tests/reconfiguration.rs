#![deny(warnings)]
#![forbid(unsafe_code)]

use ergonomics_reference::consumer::{Decision, Delivery, DeliveryBatchExt, Offset, Topic};
use ergonomics_reference::reconfiguration::{ConsumerPolicy, ConsumerPolicyPatch, PolicyError};

fn topic() -> Topic {
    "orders.created".parse().unwrap()
}

fn policy(topic: &Topic) -> ConsumerPolicy<'_> {
    ConsumerPolicy::builder()
        .topic(topic)
        .max_records(2)
        .max_buffered_records(4)
        .max_bytes(32)
        .max_attempts(3)
        .label("primary")
        .build()
        .unwrap()
}

#[path = "reconfiguration/construction.rs"]
mod construction;
#[path = "reconfiguration/processing.rs"]
mod processing;
#[path = "reconfiguration/recovery.rs"]
mod recovery;
#[path = "reconfiguration/updates.rs"]
mod updates;
