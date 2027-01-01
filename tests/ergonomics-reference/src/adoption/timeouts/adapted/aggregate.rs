//! The single timeout group carried through the blocking runtime.
//!
//! This module owns the pairing of already-validated I/O deadlines with
//! already-validated runtime pacing, and the flat reads every worker uses. It
//! validates nothing itself: each half is admitted by its own constructor.

// Adapted from zraftz/rafter-transport at
// f9fb9e68c42c373b806edb24a6f86345a8a28002.
// Changes: add defaultable named construction and generate direct/nested reads.
// The original Default, const constructor, and public getter contracts remain.
// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 zsumz
// See tests/upstream/rafter-transport-timeouts/{LICENSE,NOTICE}.

use std::time::Duration;

use super::{TransportIoTimeouts, TransportRuntimeTimeouts};

/// Finite deadlines and retry pacing for the blocking connection runtime.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, ergonomics::Builder, ergonomics::Access)]
pub struct TransportTimeouts {
    /// Complete network I/O deadline group.
    #[builder(default)]
    #[get(copy, const_fn, receiver = self)]
    io: TransportIoTimeouts,
    /// Complete retry and lifecycle duration group.
    #[builder(default)]
    #[get(copy, const_fn, receiver = self)]
    runtime: TransportRuntimeTimeouts,
}

impl TransportTimeouts {
    /// Combines independently validated I/O and runtime durations.
    #[must_use]
    pub const fn new(io: TransportIoTimeouts, runtime: TransportRuntimeTimeouts) -> Self {
        Self { io, runtime }
    }
}

#[ergonomics::forward(fields = io, copy)]
impl TransportTimeouts {
    /// TCP connect deadline for each resolved endpoint.
    #[must_use]
    pub const fn connect(self) -> Duration;

    /// End-to-end TLS and Rafter handshake deadline.
    #[must_use]
    pub const fn handshake(self) -> Duration;

    /// Established inbound read deadline.
    #[must_use]
    pub const fn read(self) -> Duration;

    /// Established outbound write deadline.
    #[must_use]
    pub const fn write(self) -> Duration;
}

#[ergonomics::forward(fields = runtime, copy)]
impl TransportTimeouts {
    /// Initial exponential retry window after a failed endpoint round.
    ///
    /// Each local-to-remote pair receives deterministic equal jitter between
    /// half and all of the current window, capped below 30 seconds.
    #[must_use]
    pub const fn redial(self) -> Duration;

    /// Sparse retry base for a configuration-blocked endpoint generation.
    ///
    /// The runtime adds deterministic local-to-remote pair jitter below 25 percent.
    #[must_use]
    pub const fn configuration_reprobe(self) -> Duration;

    /// Runtime polling interval used for shutdown responsiveness.
    #[must_use]
    pub const fn poll(self) -> Duration;

    /// Maximum graceful outbound drain period after shutdown begins.
    #[must_use]
    pub const fn shutdown_grace(self) -> Duration;
}
