#![deny(warnings)]
#![forbid(unsafe_code)]

use ergonomics_reference::consumer::{
    ConsumerOptions, Decision, Delivery, DeliveryBatchExt, Offset, Topic,
};
use ergonomics_reference::decision_protocol::{
    decision_view, decode_decision, DecisionCode, DecisionCodeParseError, DecisionDecodeError,
};

#[path = "decision_protocol/catalog.rs"]
mod catalog;
#[path = "decision_protocol/decoding.rs"]
mod decoding;
#[path = "decision_protocol/processing.rs"]
mod processing;
#[path = "decision_protocol/views.rs"]
mod views;
