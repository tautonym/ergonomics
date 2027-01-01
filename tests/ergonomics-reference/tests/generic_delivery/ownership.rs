use std::cell::Cell;
use std::rc::Rc;

use ergonomics_reference::generic_delivery::{self as api, Client, ControlledTransport};

use super::support::{accept, request, success, Probe};

#[test]
fn dropping_unpolled_shared_future_releases_request_without_transport_work() {
    let (transport, controller) = ControlledTransport::controlled();
    let client = Client::<_, 16>::new(&transport);
    let drops = Rc::new(Cell::new(0));
    let future = client.publish(request(&drops));
    assert_eq!(drops.get(), 0);
    drop(future);
    assert_eq!(drops.get(), 1);
    assert_eq!(transport.calls(), 0);
    assert_eq!(controller.snapshot().cancelled, 0);
}

#[test]
fn pending_mutable_cancellation_preserves_receipt_and_releases_exclusive_borrow() {
    let (transport, controller) = ControlledTransport::controlled();
    let mut client = Client::<_, 16>::new(&transport);
    let original = accept(client.publish_and_remember(b"first".to_vec()), &controller)
        .unwrap()
        .event_id;
    let drops = Rc::new(Cell::new(0));
    {
        let mut future = std::pin::pin!(client.publish_and_remember(request(&drops)));
        assert!(Probe::new().poll(future.as_mut()).is_pending());
        assert_eq!(drops.get(), 0);
    }
    assert_eq!(drops.get(), 1);
    assert_eq!(client.latest().unwrap().event_id, original);
    assert_eq!(controller.snapshot().cancelled, 1);
    assert_eq!(controller.snapshot().pending, 0);
    let replacement = accept(client.publish_and_remember(b"next".to_vec()), &controller).unwrap();
    assert_ne!(replacement.event_id, original);
}

#[test]
fn consuming_unpolled_client_releases_request_but_does_not_own_transport() {
    let (transport, controller) = ControlledTransport::controlled();
    let client = Client::<_, 16>::new(&transport);
    let drops = Rc::new(Cell::new(0));
    let future = client.publish_once(request(&drops));
    drop(future);
    assert_eq!(drops.get(), 1);
    assert_eq!(transport.calls(), 0);
    let another = Client::<_, 16>::new(&transport);
    assert!(accept(another.publish(b"still available".to_vec()), &controller).is_ok());
}

#[test]
fn consuming_delivery_returns_receipt_and_drops_nonclone_request_exactly_once() {
    let (transport, controller) = ControlledTransport::controlled();
    let drops = Rc::new(Cell::new(0));
    let receipt = success(accept(
        Client::<_, 16>::new(&transport).publish_once(request(&drops)),
        &controller,
    ));
    assert_eq!(receipt.payload_bytes, 5);
    assert_eq!(drops.get(), 1);
    assert_eq!(transport.calls(), 1);
}

#[test]
fn consuming_projection_retains_transport_lifetime_beyond_client_scope() {
    let (transport, _) = ControlledTransport::controlled();
    let from_method = {
        let client = Client::<_, 16>::new(&transport);
        client.into_transport()
    };
    let from_function = {
        let client = Client::<_, 16>::new(&transport);
        api::into_transport(client)
    };
    assert!(std::ptr::eq(from_method, &transport));
    assert!(std::ptr::eq(from_function, &transport));
}
