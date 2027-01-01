//! Validated transport timeout groups with named construction and field defaults.
//!
//! Adapted from `zraftz/rafter-transport` at
//! `f9fb9e68c42c373b806edb24a6f86345a8a28002`.
//! Changes: generate defaults, checked builders, const getters, and a checked
//! replacement method; keep validation and error policy in ordinary functions.
//
// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 zsumz
// See tests/upstream/rafter-transport-timeouts/{LICENSE,NOTICE}.

mod aggregate;

use std::{error::Error, fmt, time::Duration};

pub use aggregate::{TransportTimeouts, TransportTimeoutsBuilder};

pub(crate) const MAX_REDIAL_DELAY: Duration = Duration::from_secs(30);

/// Which runtime timeout violated its supported range.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum TimeoutKind {
    /// TCP connect deadline.
    Connect,
    /// Complete TLS and Rafter handshake deadline.
    Handshake,
    /// Established connection read deadline.
    Read,
    /// Established connection write deadline.
    Write,
    /// Delay before another endpoint dial round.
    Redial,
    /// Delay before sparsely probing an unchanged configuration-blocked endpoint.
    ConfigurationReprobe,
    /// Sender and listener shutdown polling interval.
    Poll,
    /// Grace period for draining accepted outbound work.
    ShutdownGrace,
}

impl fmt::Display for TimeoutKind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Connect => "connect",
            Self::Handshake => "handshake",
            Self::Read => "read",
            Self::Write => "write",
            Self::Redial => "redial",
            Self::ConfigurationReprobe => "configuration reprobe",
            Self::Poll => "poll",
            Self::ShutdownGrace => "shutdown grace",
        })
    }
}

/// Invalid blocking-runtime timeout configuration.
#[derive(Clone, Copy, Debug, Eq, PartialEq, ergonomics::Access)]
pub struct TransportTimeoutError {
    /// Timeout whose supported range was violated.
    #[get(copy, const_fn, receiver = self)]
    kind: TimeoutKind,
    /// Supported-range constraint that was violated.
    #[get(copy, const_fn, receiver = self)]
    constraint: TimeoutConstraint,
}

/// Supported-range constraint violated by a transport timeout.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum TimeoutConstraint {
    /// The timeout must be greater than zero.
    NonZero,
    /// The timeout must not exceed this duration.
    Maximum(Duration),
}

impl fmt::Display for TransportTimeoutError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.constraint {
            TimeoutConstraint::NonZero => {
                write!(formatter, "transport {} timeout must be nonzero", self.kind)
            }
            TimeoutConstraint::Maximum(maximum) => write!(
                formatter,
                "transport {} timeout must not exceed {maximum:?}",
                self.kind
            ),
        }
    }
}

impl Error for TransportTimeoutError {}

/// Network I/O deadlines for one blocking peer connection.
#[derive(Clone, Copy, Debug, Eq, PartialEq, ergonomics::Default)]
pub struct TransportIoTimeouts {
    #[default(Duration::from_millis(500))]
    connect: Duration,
    #[default(Duration::from_secs(3))]
    handshake: Duration,
    #[default(Duration::from_secs(15))]
    read: Duration,
    #[default(Duration::from_secs(3))]
    write: Duration,
}

#[ergonomics::builder]
impl TransportIoTimeouts {
    /// Validates TCP, handshake, and established-stream I/O deadlines.
    ///
    /// # Errors
    ///
    /// Returns [`TransportTimeoutError`] when any duration is zero.
    #[builder]
    pub fn new(
        connect: Duration,
        handshake: Duration,
        read: Duration,
        write: Duration,
    ) -> Result<Self, TransportTimeoutError> {
        validate([
            (TimeoutKind::Connect, connect),
            (TimeoutKind::Handshake, handshake),
            (TimeoutKind::Read, read),
            (TimeoutKind::Write, write),
        ])?;
        Ok(Self {
            connect,
            handshake,
            read,
            write,
        })
    }
}

/// Retry pacing, shutdown polling, and graceful-drain duration.
#[derive(Clone, Copy, Debug, Eq, PartialEq, ergonomics::Default)]
pub struct TransportRuntimeTimeouts {
    #[default(Duration::from_millis(100))]
    redial: Duration,
    #[default(Duration::from_secs(5 * 60))]
    configuration_reprobe: Duration,
    #[default(Duration::from_millis(25))]
    poll: Duration,
    #[default(Duration::from_secs(3))]
    shutdown_grace: Duration,
}

#[ergonomics::builder]
impl TransportRuntimeTimeouts {
    /// Validates retry and lifecycle durations.
    ///
    /// # Errors
    ///
    /// Returns [`TransportTimeoutError`] when any duration is zero or `redial`
    /// exceeds the 30-second retry ceiling.
    #[builder]
    pub fn new(
        redial: Duration,
        poll: Duration,
        shutdown_grace: Duration,
    ) -> Result<Self, TransportTimeoutError> {
        validate([
            (TimeoutKind::Redial, redial),
            (TimeoutKind::Poll, poll),
            (TimeoutKind::ShutdownGrace, shutdown_grace),
        ])?;
        if redial > MAX_REDIAL_DELAY {
            return Err(TransportTimeoutError {
                kind: TimeoutKind::Redial,
                constraint: TimeoutConstraint::Maximum(MAX_REDIAL_DELAY),
            });
        }
        Ok(Self {
            redial,
            configuration_reprobe: Duration::from_secs(5 * 60),
            poll,
            shutdown_grace,
        })
    }
}

/// Replaces the sparse recovery interval for an unchanged blocked endpoint.
///
/// The default base is five minutes. Each local-to-remote peer pair receives
/// deterministic jitter below 25 percent of this value. Discovery can
/// recover immediately with [EndpointBook::refresh](https://github.com/zraftz/rafter-transport/blob/f9fb9e68c42c373b806edb24a6f86345a8a28002/crates/rafter-transport-tls/src/endpoint/book/mutation.rs); this interval
/// is the fail-safe when no local discovery event accompanies remote repair.
///
/// # Errors
///
/// Returns [`TransportTimeoutError`] when `configuration_reprobe` is zero.
#[ergonomics::method]
pub fn with_configuration_reprobe(
    mut timeouts: TransportRuntimeTimeouts,
    configuration_reprobe: Duration,
) -> Result<TransportRuntimeTimeouts, TransportTimeoutError> {
    validate([(TimeoutKind::ConfigurationReprobe, configuration_reprobe)])?;
    timeouts.configuration_reprobe = configuration_reprobe;
    Ok(timeouts)
}

fn validate<const N: usize>(
    values: [(TimeoutKind, Duration); N],
) -> Result<(), TransportTimeoutError> {
    for (kind, value) in values {
        if value.is_zero() {
            return Err(TransportTimeoutError {
                kind,
                constraint: TimeoutConstraint::NonZero,
            });
        }
    }
    Ok(())
}
