use std::cell::Cell;
use std::rc::Rc;

use ergonomics_reference::generic_delivery::{self as api, Client, ControlledTransport, Failure};

use super::support::{accept, ready, request, Probe};

#[test]
fn encoding_is_deferred_and_a_consuming_encoder_runs_exactly_once() {
    let (transport, controller) = ControlledTransport::controlled();
    let client = Client::<_, 16>::new(&transport);
    let encoded = Cell::new(0);
    let suffix = String::from(" created");
    let mut future = std::pin::pin!(client.publish_encoded(String::from("order"), |mut text| {
        encoded.set(encoded.get() + 1);
        text.push_str(&suffix);
        drop(suffix);
        text.into_bytes()
    }));
    let probe = Probe::new();
    assert_eq!(encoded.get(), 0);
    assert_eq!(transport.calls(), 0);
    assert!(probe.poll(future.as_mut()).is_pending());
    assert_eq!(encoded.get(), 1);
    assert_eq!(transport.calls(), 1);
    assert!(probe.poll(future.as_mut()).is_pending());
    assert_eq!(encoded.get(), 1);
    assert!(controller.accept_next());
    assert!(probe.poll(future.as_mut()).is_ready());
    assert_eq!(encoded.get(), 1);
}

#[test]
fn encoding_rejection_recovers_the_encoded_candidate_before_transport_work() {
    let (transport, controller) = ControlledTransport::controlled();
    let client = Client::<_, 4>::new(&transport);
    let text = String::from("oversized");
    let pointer = text.as_ptr();
    let rejected = ready(client.publish_encoded(text, String::into_bytes)).unwrap_err();
    assert_eq!(rejected.request().as_ptr(), pointer);
    assert_eq!(
        rejected.failure(),
        &Failure::TooLarge {
            length: 9,
            limit: 4
        }
    );
    assert_eq!(transport.calls(), 0);
    assert_eq!(controller.snapshot().started, 0);
}

#[test]
fn unpolled_encoding_drops_its_owned_capture_without_running_the_encoder() {
    let (transport, controller) = ControlledTransport::controlled();
    let client = Client::<_, 16>::new(&transport);
    let drops = Rc::new(Cell::new(0));
    let captured = request(&drops);
    let encoded = Cell::new(0);
    let future = client.publish_encoded(String::from("order"), |text| {
        encoded.set(encoded.get() + 1);
        drop(captured);
        text.into_bytes()
    });
    drop(future);
    assert_eq!(drops.get(), 1);
    assert_eq!(encoded.get(), 0);
    assert_eq!(transport.calls(), 0);
    assert_eq!(controller.snapshot().started, 0);
}

#[test]
fn encoded_method_turbofish_contains_only_request_and_encoder_parameters() {
    let (direct_transport, direct_controller) = ControlledTransport::controlled();
    let direct_client = Client::<_, 16>::new(&direct_transport);
    let direct = accept(
        api::publish_encoded::<ControlledTransport, 16, String, Vec<u8>, _>(
            &direct_client,
            String::from("order"),
            String::into_bytes,
        ),
        &direct_controller,
    )
    .unwrap();
    let (method_transport, method_controller) = ControlledTransport::controlled();
    let method_client = Client::<_, 16>::new(&method_transport);
    let method = accept(
        method_client
            .publish_encoded::<String, Vec<u8>, _>(String::from("order"), String::into_bytes),
        &method_controller,
    )
    .unwrap();
    assert_eq!(direct, method);
}
