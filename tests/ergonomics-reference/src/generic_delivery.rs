//! A generic client that borrows its transport and retains a const byte limit.
//!
//! Owner parameters are inferred from `Client<'transport, T, MAX>`; request and
//! encoder parameters remain on each generated method. The authored functions
//! remain available with their full original generic argument lists.
//!
//! ```
//! use core::future::Future;
//! use core::task::{Context, Poll, Waker};
//! use ergonomics_reference::generic_delivery::{Client, ControlledTransport};
//!
//! let (transport, controller) = ControlledTransport::controlled();
//! let client = Client::<_, 16>::new(&transport);
//! assert_eq!(client.capacity(), 16);
//! let mut delivery = std::pin::pin!(client.publish::<Vec<u8>>(b"order".to_vec()));
//! let mut context = Context::from_waker(Waker::noop());
//! assert!(delivery.as_mut().poll(&mut context).is_pending());
//! assert!(controller.accept_next());
//! let Poll::Ready(Ok(receipt)) = delivery.as_mut().poll(&mut context) else {
//!     panic!("the released request must complete");
//! };
//! assert_eq!(receipt.payload_bytes, 5);
//! ```

use core::future::Future;

mod controlled;
mod operations;
mod types;

pub use controlled::ControlledTransport;
pub use operations::{
    capacity, into_transport, latest, publish, publish_and_remember, publish_encoded, publish_once,
    transport,
};
pub use types::{Failure, PublishError};

/// The application chooses its receipt, error, and native future types.
///
/// The future borrows the transport and payload for the call. There is no
/// `Clone`, `Send`, `'static`, or standard `Error` requirement. Implementations
/// choose their own delivery, allocation, and cancellation behavior.
pub trait Transport {
    /// A completed transport result, optionally borrowing the transport's data.
    type Receipt;
    /// The exact failure returned by this transport.
    type Error;

    /// Send the borrowed payload using the implementation's native future.
    fn send<'call>(
        &'call self,
        payload: &'call [u8],
    ) -> impl Future<Output = Result<Self::Receipt, Self::Error>> + 'call;
}

/// A client borrows its transport; consuming the client does not own that transport.
pub struct Client<'transport, T: Transport + ?Sized, const MAX: usize> {
    transport: &'transport T,
    latest: Option<T::Receipt>,
}

impl<'transport, T: Transport + ?Sized, const MAX: usize> Client<'transport, T, MAX> {
    /// Borrow a transport with an inclusive maximum encoded payload length.
    pub const fn new(transport: &'transport T) -> Self {
        Self {
            transport,
            latest: None,
        }
    }
}
