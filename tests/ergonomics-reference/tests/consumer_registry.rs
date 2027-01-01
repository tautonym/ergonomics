#![deny(warnings)]
#![forbid(unsafe_code)]

use ergonomics_reference::consumer::{
    ConsumerError, ConsumerOptions, Decision, Delivery, Offset, Topic,
};
use ergonomics_reference::consumer_registry::{
    ConsumerName, ConsumerNameRejection, ConsumerRegistry, NameError, RegistryError,
    MAX_CONSUMER_NAME_BYTES,
};

#[path = "consumer_registry/names.rs"]
mod names;
#[path = "consumer_registry/processing.rs"]
mod processing;
#[path = "consumer_registry/registration.rs"]
mod registration;
