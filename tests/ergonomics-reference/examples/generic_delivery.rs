use core::future::Future;
use core::task::{Context, Poll, Waker};

use ergonomics_reference::async_delivery::{Controller, TransportError};
use ergonomics_reference::generic_delivery::{Client, ControlledTransport, Failure};

fn finish<F: Future>(
    future: F,
    controller: &Controller,
    failure: Option<TransportError>,
) -> F::Output {
    let mut future = std::pin::pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    assert!(future.as_mut().poll(&mut context).is_pending());
    if let Some(error) = failure {
        controller.reject_next(error).unwrap();
    } else {
        assert!(controller.accept_next());
    }
    match future.as_mut().poll(&mut context) {
        Poll::Ready(output) => output,
        Poll::Pending => panic!("the released delivery must complete"),
    }
}

fn main() {
    let (transport, controller) = ControlledTransport::controlled();
    let mut client = Client::<_, 16>::new(&transport);
    assert_eq!(client.capacity(), 16);
    assert!(std::ptr::eq(client.transport(), &transport));

    let receipt = finish(
        client.publish_and_remember(b"order created".to_vec()),
        &controller,
        None,
    )
    .unwrap();
    println!("Remembered receipt: {receipt:?}");

    {
        let mut rejected = std::pin::pin!(client.publish(vec![0_u8; 17]));
        let mut context = Context::from_waker(Waker::noop());
        let Poll::Ready(Err(error)) = rejected.as_mut().poll(&mut context) else {
            panic!("oversized input must fail before transport work");
        };
        assert_eq!(
            error.failure(),
            &Failure::TooLarge {
                length: 17,
                limit: 16
            }
        );
        assert_eq!(error.request().len(), 17);
        assert_eq!(transport.calls(), 1);
    }

    let receipt = finish(
        client.publish_encoded::<String, Vec<u8>, _>(
            String::from("order shipped"),
            String::into_bytes,
        ),
        &controller,
        None,
    )
    .unwrap();
    println!("Encoded receipt: {receipt:?}");

    let error = finish(
        client.publish(b"retry later".to_vec()),
        &controller,
        Some(TransportError {
            code: 429,
            reason: String::from("busy"),
        }),
    )
    .unwrap_err();
    let (request, Failure::Transport(cause)) = error.into_parts() else {
        panic!("the controller supplied the transport rejection");
    };
    println!(
        "Recovered {} bytes after error {}",
        request.len(),
        cause.code
    );

    {
        let mut cancelled = std::pin::pin!(client.publish(b"cancel me".to_vec()));
        let mut context = Context::from_waker(Waker::noop());
        assert!(cancelled.as_mut().poll(&mut context).is_pending());
    }
    let borrowed_transport = client.into_transport();
    assert!(std::ptr::eq(borrowed_transport, &transport));
    let snapshot = controller.snapshot();
    assert_eq!(snapshot.pending, 0);
    assert_eq!(
        (snapshot.delivered, snapshot.rejected, snapshot.cancelled),
        (2, 1, 1)
    );
    println!("Final local accounting: {snapshot:?}");
}
