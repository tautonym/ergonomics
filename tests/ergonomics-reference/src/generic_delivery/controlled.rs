use std::cell::Cell;

use crate::async_delivery::{Controller, Event, Producer, Receipt, TransportError};

use super::Transport;

/// Adapt the existing deterministic async delivery model to the transport trait.
///
/// Event construction explicitly copies borrowed request bytes into that model's
/// owned storage. The generic client's original request stays independently
/// recoverable. The model uses Rc and remains local to one thread.
pub struct ControlledTransport {
    producer: Producer,
    calls: Cell<u64>,
}

impl ControlledTransport {
    /// Create the transport and its existing acceptance/rejection controller.
    pub fn controlled() -> (Self, Controller) {
        let (producer, controller) = Producer::controlled();
        (
            Self {
                producer,
                calls: Cell::new(0),
            },
            controller,
        )
    }

    /// Count send futures that have actually begun polling.
    pub fn calls(&self) -> u64 {
        self.calls.get()
    }
}

impl Transport for ControlledTransport {
    type Receipt = Receipt;
    type Error = TransportError;

    async fn send<'call>(&'call self, payload: &'call [u8]) -> Result<Self::Receipt, Self::Error> {
        let id = self.calls.get() + 1;
        self.calls.set(id);
        match self.producer.publish(Event::new(id, payload)).await {
            Ok(receipt) => Ok(receipt),
            Err(error) => Err(error.into_parts().1),
        }
    }
}
