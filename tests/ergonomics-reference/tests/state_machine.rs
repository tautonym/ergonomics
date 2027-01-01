#![deny(warnings)]
#![forbid(unsafe_code)]

use std::collections::HashSet;
use std::error::Error;

use ergonomics_reference::state_machine::{
    ApplyError, Command, Condition, Delete, Key, KeyError, Outcome, Payload, Put, Revision,
    StateMachine, MAX_KEY_BYTES, MAX_PAYLOAD_BYTES,
};

fn key(value: &str) -> Key {
    value.parse().expect("valid test key")
}

fn put(name: &str, bytes: &[u8], condition: Condition) -> Command {
    Command::Put(
        Put::builder()
            .key(key(name))
            .payload(Payload::new(bytes.to_vec()).unwrap())
            .condition(condition)
            .build(),
    )
}

fn delete(name: &str, condition: Condition) -> Command {
    Command::Delete(
        Delete::builder()
            .key(key(name))
            .condition(condition)
            .build(),
    )
}

#[path = "state_machine/deletes.rs"]
mod deletes;
#[path = "state_machine/methods.rs"]
mod methods;
#[path = "state_machine/snapshots_and_outcomes.rs"]
mod snapshots_and_outcomes;
#[path = "state_machine/values.rs"]
mod values;
#[path = "state_machine/writes.rs"]
mod writes;
