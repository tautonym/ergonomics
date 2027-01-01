use ergonomics_reference::generic_delivery::{self as api, Client, ControlledTransport, Failure};
use std::cell::Cell;
use std::rc::Rc;

use super::support::{accept, ready};

#[test]
fn size_rejection_recovers_the_exact_request_before_transport_work() {
    let (transport, controller) = ControlledTransport::controlled();
    let client = Client::<_, 4>::new(&transport);
    let request = b"oversized".to_vec();
    let pointer = request.as_ptr();
    let error = ready(client.publish(request)).unwrap_err();
    assert_eq!(error.request().as_ptr(), pointer);
    assert_eq!(
        error.failure(),
        &Failure::TooLarge {
            length: 9,
            limit: 4
        }
    );
    let (request, failure) = error.into_parts();
    assert_eq!(request.as_ptr(), pointer);
    assert_eq!(
        failure,
        Failure::TooLarge {
            length: 9,
            limit: 4
        }
    );
    assert_eq!(transport.calls(), 0);
    assert_eq!(controller.snapshot().started, 0);
}

#[test]
fn direct_function_has_the_same_size_policy_and_keeps_its_full_turbofish() {
    let (transport, controller) = ControlledTransport::controlled();
    let client = Client::<_, 4>::new(&transport);
    let direct = ready(api::publish::<ControlledTransport, 4, Vec<u8>>(
        &client,
        b"oversized".to_vec(),
    ))
    .unwrap_err();
    let method = ready(client.publish::<Vec<u8>>(b"oversized".to_vec())).unwrap_err();
    assert_eq!(direct.failure(), method.failure());
    assert_eq!(direct.request(), method.request());
    assert_eq!(transport.calls(), 0);
    assert_eq!(controller.snapshot().started, 0);
}

#[test]
fn exact_limit_is_inclusive_and_different_owner_constants_select_different_limits() {
    let (transport, controller) = ControlledTransport::controlled();
    let small = Client::<_, 4>::new(&transport);
    let large = Client::<_, 5>::new(&transport);
    assert!(ready(small.publish(b"order".to_vec())).is_err());
    let receipt = accept(large.publish(b"order".to_vec()), &controller).unwrap();
    assert_eq!(receipt.payload_bytes, 5);
    assert_eq!(transport.calls(), 1);
    assert_eq!(controller.snapshot().delivered, 1);
}

#[test]
fn zero_limit_accepts_empty_requests_and_rejects_nonempty_requests() {
    let (transport, controller) = ControlledTransport::controlled();
    let client = Client::<_, 0>::new(&transport);
    let receipt = accept(client.publish(Vec::<u8>::new()), &controller).unwrap();
    assert_eq!(receipt.payload_bytes, 0);
    assert!(ready(client.publish(vec![1])).is_err());
    assert_eq!(transport.calls(), 1);
}

#[test]
fn validation_failure_keeps_the_previous_remembered_receipt() {
    let (transport, controller) = ControlledTransport::controlled();
    let mut client = Client::<_, 5>::new(&transport);
    let id = accept(client.publish_and_remember(b"first".to_vec()), &controller)
        .unwrap()
        .event_id;
    let error = ready(client.publish_and_remember(b"too long".to_vec())).unwrap_err();
    assert_eq!(
        error.failure(),
        &Failure::TooLarge {
            length: 8,
            limit: 5
        }
    );
    assert_eq!(client.latest().unwrap().event_id, id);
    assert_eq!(transport.calls(), 1);
}

#[derive(Debug)]
struct ChangingRequest(Rc<Cell<usize>>);

impl AsRef<[u8]> for ChangingRequest {
    fn as_ref(&self) -> &[u8] {
        let calls = self.0.get();
        self.0.set(calls + 1);
        if calls == 0 {
            b"ok"
        } else {
            b"too long"
        }
    }
}

#[test]
fn transport_receives_the_same_single_byte_view_that_passed_validation() {
    let (transport, controller) = ControlledTransport::controlled();
    let client = Client::<_, 2>::new(&transport);
    let calls = Rc::new(Cell::new(0));
    let receipt = accept(
        client.publish(ChangingRequest(Rc::clone(&calls))),
        &controller,
    )
    .unwrap();
    assert_eq!(calls.get(), 1);
    assert_eq!(receipt.payload_bytes, 2);
}
