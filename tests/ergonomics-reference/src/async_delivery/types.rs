use std::rc::Rc;

/// An owned event handle with a shared, immutable payload.
///
/// The event deliberately does not implement `Clone`. Supplying an existing
/// `Rc<[u8]>` moves that handle without copying its bytes. Supplying a byte slice
/// explicitly asks this constructor to allocate its owned payload. `Rc` also
/// lets the reference tests observe exactly when captured handles are dropped.
#[derive(Debug)]
pub struct Event {
    id: u64,
    payload: Rc<[u8]>,
}

impl Event {
    /// Create an event with an application identifier and immutable bytes.
    pub fn new(id: u64, payload: impl Into<Rc<[u8]>>) -> Self {
        Self {
            id,
            payload: payload.into(),
        }
    }

    /// The application identifier, unchanged by transport completion.
    pub fn id(&self) -> u64 {
        self.id
    }

    /// Borrow the exact payload bytes.
    pub fn payload(&self) -> &[u8] {
        &self.payload
    }
}

/// Evidence that this local transport observed an accepted completion.
///
/// This is not a broker acknowledgement or a durability claim.
#[derive(Debug, PartialEq, Eq)]
pub struct Receipt {
    /// Identifier supplied by the application.
    pub event_id: u64,
    /// Exact payload length.
    pub payload_bytes: usize,
    /// One-based request sequence assigned on the first poll.
    pub attempt: usize,
}

/// An application-supplied rejection moved through the transport unchanged.
#[derive(Debug, PartialEq, Eq, ergonomics::Error)]
#[error("transport rejected delivery ({code}): {reason}")]
pub struct TransportError {
    /// Application-defined rejection code.
    pub code: u16,
    /// Owned explanation supplied by the controller.
    pub reason: String,
}

/// A rejected event and the precise error that rejected it.
#[derive(Debug, ergonomics::Error)]
#[error("delivery failed: {cause}")]
pub struct PublishError {
    pub(super) event: Event,
    #[source]
    pub(super) cause: TransportError,
}

impl PublishError {
    /// Borrow the rejected event without copying its payload.
    pub fn event(&self) -> &Event {
        &self.event
    }

    /// Borrow the exact transport rejection.
    pub fn cause(&self) -> &TransportError {
        &self.cause
    }

    /// Recover both the event and its rejection for an explicit caller policy.
    pub fn into_parts(self) -> (Event, TransportError) {
        (self.event, self.cause)
    }
}

/// An instantaneous accounting view of the deterministic transport.
///
/// `started == pending + delivered + rejected + cancelled`. A controller's
/// release leaves a request pending until its future observes that release or
/// is dropped. Counters describe this model, not an external system.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Snapshot {
    /// Requests whose futures have been polled at least once.
    pub started: usize,
    /// Started requests whose futures have not completed or been dropped.
    pub pending: usize,
    /// Accepted requests whose successful result has been polled.
    pub delivered: usize,
    /// Rejected requests whose error result has been polled.
    pub rejected: usize,
    /// Started requests dropped before their result was polled.
    pub cancelled: usize,
}
