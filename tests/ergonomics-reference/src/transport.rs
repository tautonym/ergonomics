//! Validated connection options and borrowed frame preparation.
//!
//! The module plans capacity without opening a socket. Values keep their
//! invariants in ordinary constructors; generation provides the checked builder,
//! selected updates, views, conversions, and named call.
//!
//! ```
//! use ergonomics_reference::transport::{
//!     prepare_frame_builder, ConnectionPlan, TransportOptions, FRAME_HEADER_BYTES,
//! };
//!
//! let options = TransportOptions::default()
//!     .with_max_frame_bytes(64)
//!     .with_max_buffered_bytes(96);
//! let plan = ConnectionPlan::builder()
//!     .endpoint("127.0.0.1:7000".parse()?)
//!     .options(options)
//!     .build()?;
//!
//! let payload = b"append entries".to_vec();
//! let frame = prepare_frame_builder()
//!     .plan(&plan)
//!     .payload(&payload)
//!     .queued_bytes(16)
//!     .label("replication")
//!     .call()?;
//!
//! assert_eq!(frame.wire_bytes(), FRAME_HEADER_BYTES + payload.len());
//! assert_eq!(frame.buffered_bytes(), 16 + frame.wire_bytes());
//! assert!(core::ptr::eq(frame.payload(), payload.as_slice()));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

use std::net::{AddrParseError, SocketAddr};
use std::time::Duration;

/// Fixed framing allowance used by this reference's capacity model.
///
/// This module does not define a wire encoding or serialize the frame.
pub const FRAME_HEADER_BYTES: usize = 16;

/// A socket-address literal with a nonzero destination port.
///
/// Parsing accepts the standard IPv4 and bracketed IPv6 socket-address syntax.
/// It does not resolve hostnames or test reachability. Every construction route
/// validates the port; borrowing or extracting the inner address stays explicit.
#[derive(
    Debug,
    ergonomics::Clone,
    ergonomics::Copy,
    ergonomics::PartialEq,
    ergonomics::Eq,
    ergonomics::Hash,
    ergonomics::Value,
    ergonomics::Display,
)]
#[value(
    try_from = Self::new,
    from_str = Self::parse_address,
    error = EndpointError,
    as_ref,
    into_inner,
)]
#[display(transparent)]
pub struct Endpoint(SocketAddr);

impl Endpoint {
    /// Checks an already parsed address before using it as a destination.
    pub fn new(address: SocketAddr) -> Result<Self, EndpointError> {
        if address.port() == 0 {
            return Err(EndpointError::ZeroPort);
        }
        Ok(Self(address))
    }

    fn parse_address(value: &str) -> Result<Self, EndpointError> {
        Self::new(value.parse()?)
    }
}

/// Why a checked destination could not be constructed.
#[derive(Debug, ergonomics::Error)]
pub enum EndpointError {
    /// The input is not a socket-address literal.
    #[error("invalid destination address: {0}")]
    InvalidAddress(#[from] AddrParseError),
    /// Port zero is unsuitable as the configured destination.
    #[error("destination port must be greater than zero")]
    ZeroPort,
}

/// Editable input options; [`ConnectionPlan`] validates their combination.
///
/// Keeping the default policy on this value lets direct and builder-based
/// construction share it. Selected `with_*` methods consume and replace an
/// input option. They do not claim to create a validated connection plan.
#[derive(
    Debug,
    ergonomics::Clone,
    ergonomics::PartialEq,
    ergonomics::Eq,
    ergonomics::Default,
    ergonomics::With,
    ergonomics::Access,
)]
pub struct TransportOptions {
    /// Maximum time allowed for a future caller to establish the connection.
    #[default(Duration::from_secs(5))]
    #[with]
    #[get(copy)]
    connect_timeout: Duration,
    /// Maximum complete frame size, including [`FRAME_HEADER_BYTES`].
    #[default(1_048_576)]
    #[with]
    #[get(copy)]
    max_frame_bytes: usize,
    /// Maximum total queued bytes, including framing allowances.
    #[default(8_388_608)]
    #[with]
    #[get(copy)]
    max_buffered_bytes: usize,
}

/// A destination and a validated, immutable set of limits.
///
/// The constructor and generated constructor builder share validation. Access
/// exposes copies and borrows; there is no generated replacement method on the
/// validated plan.
#[derive(Debug, ergonomics::Clone, ergonomics::Access)]
pub struct ConnectionPlan {
    #[get(copy)]
    endpoint: Endpoint,
    #[get]
    options: TransportOptions,
}

#[ergonomics::builder]
impl ConnectionPlan {
    /// Validates the destination's options together.
    ///
    /// The named builder requires an endpoint and defaults the whole options
    /// value when omitted. Supplied options go through these same checks.
    #[builder]
    pub fn new(
        endpoint: Endpoint,
        #[builder(default)] options: TransportOptions,
    ) -> Result<Self, PlanError> {
        if options.connect_timeout.is_zero() {
            return Err(PlanError::ZeroTimeout);
        }
        if options.max_frame_bytes < FRAME_HEADER_BYTES {
            return Err(PlanError::FrameTooSmall {
                actual: options.max_frame_bytes,
                minimum: FRAME_HEADER_BYTES,
            });
        }
        if options.max_buffered_bytes < options.max_frame_bytes {
            return Err(PlanError::BufferTooSmall {
                frame: options.max_frame_bytes,
                buffered: options.max_buffered_bytes,
            });
        }
        Ok(Self { endpoint, options })
    }
}

/// Why editable options could not become a validated plan.
#[derive(Debug, ergonomics::PartialEq, ergonomics::Eq, ergonomics::Error)]
pub enum PlanError {
    /// Connecting must have a positive timeout.
    #[error("connect timeout must be greater than zero")]
    ZeroTimeout,
    /// The frame limit cannot even hold the fixed framing allowance.
    #[error("frame limit {actual} is smaller than the {minimum}-byte header")]
    FrameTooSmall {
        /// Configured frame limit.
        actual: usize,
        /// Minimum limit required by the reference framing model.
        minimum: usize,
    },
    /// The buffer must be able to accommodate one maximum-size frame.
    #[error("buffer limit {buffered} is smaller than frame limit {frame}")]
    BufferTooSmall {
        /// Configured frame limit.
        frame: usize,
        /// Configured buffer limit.
        buffered: usize,
    },
}

/// A borrowed frame and the byte accounting checked for it.
///
/// The payload and optional label keep their caller-owned lifetimes. The
/// destination is copied from the validated plan, so this value need not retain
/// a borrow of that plan. Accepting it does not itself reserve or enqueue bytes.
#[derive(Debug, ergonomics::Access, ergonomics::Display)]
#[display("{endpoint}: {wire_bytes} bytes, {buffered_bytes} buffered")]
pub struct PreparedFrame<'a> {
    #[get(copy)]
    endpoint: Endpoint,
    #[get(copy)]
    payload: &'a [u8],
    #[get(copy)]
    label: Option<&'a str>,
    #[get(copy)]
    wire_bytes: usize,
    #[get(copy)]
    buffered_bytes: usize,
}

/// Why a frame cannot fit the supplied capacity snapshot.
#[derive(Debug, ergonomics::PartialEq, ergonomics::Eq, ergonomics::Error)]
pub enum FrameError {
    /// A size addition would overflow usize.
    #[error("frame byte accounting overflowed")]
    LengthOverflow,
    /// The complete frame is larger than the configured per-frame limit.
    #[error("frame has {actual} bytes but the limit is {maximum}")]
    FrameTooLarge {
        /// Payload plus framing allowance.
        actual: usize,
        /// Configured complete-frame limit.
        maximum: usize,
    },
    /// Existing queued bytes plus the frame exceed the buffer limit.
    #[error("cannot queue {requested} bytes after {queued} bytes with capacity {capacity}")]
    QueueFull {
        /// Existing caller-supplied queued byte count.
        queued: usize,
        /// Complete new frame size.
        requested: usize,
        /// Configured total buffer limit.
        capacity: usize,
    },
}

/// Checks one payload against frame and total-buffer limits.
///
/// `queued_bytes` is a caller-owned capacity snapshot. A successful result
/// reports the proposed new total; the caller decides when to enqueue it.
/// The operation borrows the payload and does not mutate the plan or a queue.
///
/// The named-call builder defaults `queued_bytes` to zero and `label` to None.
/// A label is borrowed observer metadata and is not part of the wire accounting.
/// `AsRef::as_ref` runs once when the call executes, including a rejected call;
/// merely constructing or dropping its builder does not inspect the payload.
/// A custom AsRef implementation retains its ordinary effects.
#[ergonomics::builder]
pub fn prepare_frame<'plan, 'payload, P>(
    plan: &'plan ConnectionPlan,
    payload: &'payload P,
    #[builder(default = 0)] queued_bytes: usize,
    label: Option<&'payload str>,
) -> Result<PreparedFrame<'payload>, FrameError>
where
    P: ?Sized + AsRef<[u8]>,
{
    let payload = payload.as_ref();
    let wire_bytes = payload
        .len()
        .checked_add(FRAME_HEADER_BYTES)
        .ok_or(FrameError::LengthOverflow)?;
    if wire_bytes > plan.options.max_frame_bytes {
        return Err(FrameError::FrameTooLarge {
            actual: wire_bytes,
            maximum: plan.options.max_frame_bytes,
        });
    }
    let buffered_bytes = queued_bytes
        .checked_add(wire_bytes)
        .ok_or(FrameError::LengthOverflow)?;
    if buffered_bytes > plan.options.max_buffered_bytes {
        return Err(FrameError::QueueFull {
            queued: queued_bytes,
            requested: wire_bytes,
            capacity: plan.options.max_buffered_bytes,
        });
    }
    Ok(PreparedFrame {
        endpoint: plan.endpoint,
        payload,
        label,
        wire_bytes,
        buffered_bytes,
    })
}
