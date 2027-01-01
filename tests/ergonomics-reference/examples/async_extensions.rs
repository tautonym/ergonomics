use core::future::Future;
use core::task::{Context, Poll, Waker};

use ergonomics_reference::async_delivery::{Controller, TransportError};
use ergonomics_reference::async_extensions::BatchPublishExt;
use ergonomics_reference::generic_delivery::{Client, ControlledTransport, Failure};

fn finish<F: Future>(
    future: F,
    controller: &Controller,
    reject_on_start: Option<usize>,
) -> F::Output {
    let mut future = std::pin::pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    for _ in 0..8 {
        match future.as_mut().poll(&mut context) {
            Poll::Ready(output) => return output,
            Poll::Pending => {
                if reject_on_start == Some(controller.snapshot().started) {
                    controller
                        .reject_next(TransportError {
                            code: 429,
                            reason: String::from("try this suffix again"),
                        })
                        .unwrap();
                } else {
                    assert!(controller.accept_next());
                }
            }
        }
    }
    panic!("the example batch must finish within its bounded request count");
}

fn main() {
    let (transport, controller) = ControlledTransport::controlled();
    let client = Client::<_, 16>::new(&transport);
    let requests = [b"order".to_vec(), b"invoice".to_vec(), b"shipment".to_vec()];

    let first = finish(
        requests.as_slice().publish_batch(&client),
        &controller,
        Some(2),
    );
    assert_eq!(first.completed.len(), 1);
    assert!(std::ptr::eq(first.remaining, &requests[1..]));
    let Some(Failure::Transport(cause)) = first.failure else {
        panic!("the second request must return the controlled rejection");
    };
    println!(
        "Completed {} request; retained {} requests after error {}",
        first.completed.len(),
        first.remaining.len(),
        cause.code
    );

    let retry = finish(first.remaining.publish_batch(&client), &controller, None);
    assert_eq!(retry.completed.len(), 2);
    assert!(retry.remaining.is_empty());
    assert!(retry.failure.is_none());
    println!(
        "Explicit retry completed {} requests",
        retry.completed.len()
    );

    let snapshot = controller.snapshot();
    assert_eq!(snapshot.started, 4);
    assert_eq!(snapshot.delivered, 3);
    assert_eq!(snapshot.rejected, 1);
    assert_eq!(snapshot.cancelled, 0);
    assert_eq!(snapshot.pending, 0);
    println!("Final local accounting: {snapshot:?}");
}
