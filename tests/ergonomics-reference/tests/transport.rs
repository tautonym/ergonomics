#![deny(warnings)]
#![forbid(unsafe_code)]

use std::cell::Cell;
use std::collections::HashSet;
use std::error::Error;
use std::net::{AddrParseError, SocketAddr};
use std::time::Duration;

use ergonomics_reference::transport::{
    prepare_frame, prepare_frame_builder, ConnectionPlan, Endpoint, EndpointError, FrameError,
    PlanError, TransportOptions, FRAME_HEADER_BYTES,
};

fn endpoint() -> Endpoint {
    "127.0.0.1:7000".parse().unwrap()
}

fn plan(frame: usize, buffer: usize) -> ConnectionPlan {
    ConnectionPlan::builder()
        .endpoint(endpoint())
        .options(
            TransportOptions::default()
                .with_max_frame_bytes(frame)
                .with_max_buffered_bytes(buffer),
        )
        .build()
        .unwrap()
}

#[path = "transport/borrowing.rs"]
mod borrowing;
#[path = "transport/capacity.rs"]
mod capacity;
#[path = "transport/configuration.rs"]
mod configuration;
