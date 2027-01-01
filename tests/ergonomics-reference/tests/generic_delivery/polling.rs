use core::task::Poll;

use ergonomics_reference::async_delivery::TransportError;
use ergonomics_reference::generic_delivery::{self as api, Client, ControlledTransport, Failure};

use super::support::{accept, reject, Probe};

#[test]
fn method_is_lazy_and_waits_for_the_transports_wakeup() {
    let (transport, controller) = ControlledTransport::controlled();
    let client = Client::<_, 16>::new(&transport);
    let probe = Probe::new();
    let mut future = std::pin::pin!(client.publish(b"order".to_vec()));
    assert_eq!(transport.calls(), 0);
    assert_eq!(controller.snapshot().started, 0);
    assert!(probe.poll(future.as_mut()).is_pending());
    assert_eq!(transport.calls(), 1);
    assert!(probe.poll(future.as_mut()).is_pending());
    assert_eq!(controller.snapshot().started, 1);
    assert_eq!(probe.wakes(), 0);
    assert!(controller.accept_next());
    assert_eq!(probe.wakes(), 1);
    let Poll::Ready(Ok(receipt)) = probe.poll(future.as_mut()) else {
        panic!("released request must complete");
    };
    assert_eq!(receipt.payload_bytes, 5);
    assert_eq!(controller.snapshot().delivered, 1);
}

#[test]
fn direct_and_method_calls_return_the_same_transport_receipt() {
    let (direct_transport, direct_controller) = ControlledTransport::controlled();
    let direct_client = Client::<_, 16>::new(&direct_transport);
    let direct = accept(
        api::publish(&direct_client, b"order".to_vec()),
        &direct_controller,
    )
    .unwrap();
    let (method_transport, method_controller) = ControlledTransport::controlled();
    let method_client = Client::<_, 16>::new(&method_transport);
    let method = accept(method_client.publish(b"order".to_vec()), &method_controller).unwrap();
    assert_eq!(direct, method);
    assert_eq!(direct_controller.snapshot(), method_controller.snapshot());
}

#[test]
fn rejection_retains_original_request_and_exact_associated_transport_error() {
    let (transport, controller) = ControlledTransport::controlled();
    let client = Client::<_, 16>::new(&transport);
    let request = b"order".to_vec();
    let request_pointer = request.as_ptr();
    let cause = TransportError {
        code: 429,
        reason: String::from("busy"),
    };
    let cause_pointer = cause.reason.as_ptr();
    let rejected = reject(client.publish(request), &controller, cause).unwrap_err();
    let (request, Failure::Transport(cause)) = rejected.into_parts() else {
        panic!("expected transport rejection");
    };
    assert_eq!(request.as_ptr(), request_pointer);
    assert_eq!(cause.reason.as_ptr(), cause_pointer);
    assert_eq!(cause.code, 429);
    assert_eq!(controller.snapshot().rejected, 1);
}

#[test]
fn simultaneous_shared_calls_keep_their_own_results_when_polled_in_reverse() {
    let (transport, controller) = ControlledTransport::controlled();
    let client = Client::<_, 16>::new(&transport);
    let probe = Probe::new();
    let mut first = std::pin::pin!(client.publish(b"a".to_vec()));
    let mut second = std::pin::pin!(client.publish(b"second".to_vec()));
    assert!(probe.poll(first.as_mut()).is_pending());
    assert!(probe.poll(second.as_mut()).is_pending());
    assert!(controller.accept_next());
    assert!(controller.accept_next());
    let Poll::Ready(Ok(second_receipt)) = probe.poll(second.as_mut()) else {
        panic!("second delivery is ready");
    };
    let Poll::Ready(Ok(first_receipt)) = probe.poll(first.as_mut()) else {
        panic!("first delivery is ready");
    };
    assert_eq!(
        (first_receipt.event_id, first_receipt.payload_bytes),
        (1, 1)
    );
    assert_eq!(
        (second_receipt.event_id, second_receipt.payload_bytes),
        (2, 6)
    );
    assert_eq!(controller.snapshot().delivered, 2);
}

#[test]
fn mutable_success_returns_a_borrow_of_the_exact_stored_receipt() {
    let (transport, controller) = ControlledTransport::controlled();
    let mut client = Client::<_, 16>::new(&transport);
    let stored = accept(client.publish_and_remember(b"order".to_vec()), &controller).unwrap();
    let pointer = stored as *const _;
    assert_eq!(stored.payload_bytes, 5);
    assert_eq!(client.latest().unwrap() as *const _, pointer);
    assert!(std::ptr::eq(
        api::latest(&client).unwrap(),
        client.latest().unwrap()
    ));
}
