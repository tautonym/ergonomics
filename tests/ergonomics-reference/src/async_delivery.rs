//! Native async methods over a deterministic, explicitly controlled transport.
//!
//! The first poll registers a request and returns `Pending`. A controller then
//! accepts or rejects that request and wakes its task. The next poll observes
//! the result. This local fixture models suspension and cancellation; it does
//! not open a connection, persist events, or promise remote cancellation.
//!
//! ```
//! use core::future::Future;
//! use core::task::{Context, Poll, Waker};
//! use ergonomics_reference::async_delivery::{Event, Producer};
//!
//! let (producer, controller) = Producer::controlled();
//! let event = Event::new(7, b"order created".as_slice());
//! let mut delivery = std::pin::pin!(producer.publish(event));
//! let mut context = Context::from_waker(Waker::noop());
//! assert_eq!(controller.snapshot().started, 0);
//! assert!(delivery.as_mut().poll(&mut context).is_pending());
//! assert!(controller.accept_next());
//! let Poll::Ready(Ok(receipt)) = delivery.as_mut().poll(&mut context) else {
//!     panic!("the released request must complete");
//! };
//! assert_eq!(receipt.event_id, 7);
//! assert_eq!(controller.snapshot().delivered, 1);
//! ```

mod transport;
mod types;

pub use transport::Controller;
pub use types::{Event, PublishError, Receipt, Snapshot, TransportError};

use transport::Transport;

/// A concrete owner with native shared, mutable, and consuming async methods.
///
/// The controlled transport uses `Rc` and is intentionally local to one thread.
/// Neither the authored functions nor the generated wrappers add `Send` or
/// `'static` requirements. The latest receipt changes only after a successful
/// [`publish_and_remember`] completion.
pub struct Producer {
    transport: Transport,
    latest: Option<Receipt>,
}

impl Producer {
    /// Create a producer and the controller that resolves its pending requests.
    pub fn controlled() -> (Self, Controller) {
        let (transport, controller) = Transport::controlled();
        (
            Self {
                transport,
                latest: None,
            },
            controller,
        )
    }

    /// Borrow the most recent receipt stored by `publish_and_remember`.
    pub fn latest(&self) -> Option<&Receipt> {
        self.latest.as_ref()
    }
}

/// Deliver an owned event while borrowing its producer.
///
/// Creating either `publish(&producer, event)` or `producer.publish(event)`
/// captures its arguments. Neither form starts transport work until polled.
/// An error retains the exact event and the controller's transport error.
#[ergonomics::method]
pub async fn publish(producer: &Producer, event: Event) -> Result<Receipt, PublishError> {
    producer.transport.send(event).await
}

/// Deliver an event, then store and borrow its successful receipt.
///
/// The exclusive producer borrow lasts through suspension. A rejection or a
/// cancelled pending future preserves the previous receipt. The returned borrow
/// is tied to this producer; no receipt clone or allocation is introduced.
#[ergonomics::method]
pub async fn publish_and_remember(
    producer: &mut Producer,
    event: Event,
) -> Result<&Receipt, PublishError> {
    let receipt = producer.transport.send(event).await?;
    producer.latest = Some(receipt);
    Ok(producer.latest.as_ref().expect("receipt was just stored"))
}

/// Consume a producer to deliver one event.
///
/// The future owns the producer and event from creation. Dropping it releases
/// both, even before its first poll. This operation is not a network close or a
/// flush of external work; this model has no external work queue.
#[ergonomics::method]
pub async fn publish_once(producer: Producer, event: Event) -> Result<Receipt, PublishError> {
    producer.transport.send(event).await
}
