use core::future::Future;
use core::task::{Context, Poll, Waker};

use ergonomics_reference::async_delivery::{
    Controller, Event, Producer, PublishError, TransportError,
};

fn accepted<F: Future>(future: F, controller: &Controller) -> F::Output {
    let mut future = std::pin::pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    assert!(future.as_mut().poll(&mut context).is_pending());
    println!("Suspended: {:?}", controller.snapshot());
    assert!(controller.accept_next());
    let Poll::Ready(output) = future.as_mut().poll(&mut context) else {
        panic!("a released request must complete on its next poll");
    };
    output
}

fn main() -> Result<(), PublishError> {
    let (mut producer, controller) = Producer::controlled();
    let receipt = accepted(
        producer.publish(Event::new(7, b"order created".as_slice())),
        &controller,
    )?;
    println!(
        "Accepted event {}: {} bytes",
        receipt.event_id, receipt.payload_bytes
    );

    let latest = accepted(
        producer.publish_and_remember(Event::new(8, b"order updated".as_slice())),
        &controller,
    )?;
    println!("Borrowed the stored receipt for event {}", latest.event_id);

    let error = {
        let mut future = std::pin::pin!(
            producer.publish_and_remember(Event::new(9, b"retry explicitly".as_slice(),))
        );
        let mut context = Context::from_waker(Waker::noop());
        assert!(future.as_mut().poll(&mut context).is_pending());
        controller
            .reject_next(TransportError {
                code: 429,
                reason: String::from("partition is busy"),
            })
            .unwrap();
        let Poll::Ready(Err(error)) = future.as_mut().poll(&mut context) else {
            panic!("the rejection must be returned unchanged");
        };
        error
    };
    let (event, cause) = error.into_parts();
    println!("Recovered event {} after {cause}", event.id());
    assert_eq!(producer.latest().unwrap().event_id, 8);

    {
        let mut future =
            std::pin::pin!(producer.publish(Event::new(10, b"cancel locally".as_slice(),)));
        let mut context = Context::from_waker(Waker::noop());
        assert!(future.as_mut().poll(&mut context).is_pending());
    }
    assert_eq!(controller.snapshot().cancelled, 1);
    assert_eq!(controller.snapshot().pending, 0);
    println!("Finished: {:?}", controller.snapshot());
    println!("These receipts and cancellations describe the local model only.");
    Ok(())
}
