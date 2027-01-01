#![deny(warnings)]
#![forbid(unsafe_code)]

use std::cell::Cell;
use std::time::Duration;

use ergonomics_reference::consumer::{
    process_batch, process_batch_builder, ConsumerError, ConsumerOptions, Decision, Delivery,
    Offset, Topic, TopicError,
};

fn topic() -> Topic {
    "orders.created".parse().unwrap()
}

fn delivery(offset: u64, payload: &[u8]) -> Delivery<'_> {
    Delivery::builder()
        .offset(offset)
        .payload(payload)
        .build()
        .unwrap()
}

#[path = "consumer/budgets.rs"]
mod budgets;
#[path = "consumer/call_parity.rs"]
mod call_parity;
#[path = "consumer/extension_preflight.rs"]
mod extension_preflight;
#[path = "consumer/extensions.rs"]
mod extensions;
#[path = "consumer/inputs.rs"]
mod inputs;
#[path = "consumer/preflight.rs"]
mod preflight;
#[path = "consumer/retry.rs"]
mod retry;
