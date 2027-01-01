use super::*;

#[test]
fn direct_and_generated_shared_calls_return_the_same_receipt() {
    let (direct, direct_control) = Producer::controlled();
    let (method, method_control) = Producer::controlled();
    let expected = accept(publish(&direct, event(7)), &direct_control).unwrap();
    let actual = accept(method.publish(event(7)), &method_control).unwrap();
    assert_eq!(actual, expected);
    assert_eq!(actual.event_id, 7);
    assert_eq!(actual.payload_bytes, 13);
    assert_eq!(actual.attempt, 1);
    assert_eq!(method_control.snapshot(), direct_control.snapshot());
}

#[test]
fn direct_and_generated_errors_preserve_owned_payload_and_error_buffers() {
    let (direct, direct_control) = Producer::controlled();
    let (method, method_control) = Producer::controlled();
    let payload: Rc<[u8]> = Rc::from(b"retry later".as_slice());
    let payload_address = payload.as_ptr();
    let direct_error = rejection();
    let direct_address = direct_error.reason.as_ptr();
    let method_error = rejection();
    let method_address = method_error.reason.as_ptr();
    let expected = reject(
        publish(&direct, Event::new(7, Rc::clone(&payload))),
        &direct_control,
        direct_error,
    )
    .unwrap_err();
    let actual = reject(
        method.publish(Event::new(7, Rc::clone(&payload))),
        &method_control,
        method_error,
    )
    .unwrap_err();
    assert_eq!(actual.event().payload().as_ptr(), payload_address);
    assert_eq!(expected.event().payload().as_ptr(), payload_address);
    assert_eq!(actual.cause().reason.as_ptr(), method_address);
    assert_eq!(expected.cause().reason.as_ptr(), direct_address);
    let (event, cause) = actual.into_parts();
    assert_eq!(event.id(), expected.event().id());
    assert_eq!(&cause, expected.cause());
    assert_eq!(method_control.snapshot(), direct_control.snapshot());
    assert_eq!(method_control.snapshot().rejected, 1);
}

#[test]
fn dropping_pending_direct_and_generated_calls_has_the_same_accounting() {
    let (direct, direct_control) = Producer::controlled();
    let (method, method_control) = Producer::controlled();
    {
        let mut direct = std::pin::pin!(publish(&direct, event(7)));
        let mut method = std::pin::pin!(method.publish(event(7)));
        assert!(poll(direct.as_mut(), Waker::noop()).is_pending());
        assert!(poll(method.as_mut(), Waker::noop()).is_pending());
    }
    assert_eq!(method_control.snapshot(), direct_control.snapshot());
    assert_eq!(method_control.snapshot().cancelled, 1);
}

#[test]
fn direct_and_generated_consuming_calls_return_the_same_receipt() {
    let (direct, direct_control) = Producer::controlled();
    let (method, method_control) = Producer::controlled();
    let expected = accept(publish_once(direct, event(7)), &direct_control).unwrap();
    let actual = accept(method.publish_once(event(7)), &method_control).unwrap();
    assert_eq!(actual, expected);
    assert_eq!(method_control.snapshot(), direct_control.snapshot());
}

#[test]
fn two_shared_requests_receive_their_own_outcome_in_start_order() {
    let (producer, controller) = Producer::controlled();
    let mut first = std::pin::pin!(producer.publish(event(7)));
    let mut second = std::pin::pin!(publish(&producer, event(8)));
    assert!(poll(first.as_mut(), Waker::noop()).is_pending());
    assert!(poll(second.as_mut(), Waker::noop()).is_pending());
    assert!(controller.accept_next());
    controller.reject_next(rejection()).unwrap();
    let Poll::Ready(Err(error)) = poll(second.as_mut(), Waker::noop()) else {
        panic!("second request must observe its own rejection");
    };
    assert_eq!(error.event().id(), 8);
    let Poll::Ready(Ok(receipt)) = poll(first.as_mut(), Waker::noop()) else {
        panic!("first request must observe its own acceptance");
    };
    assert_eq!(receipt.event_id, 7);
    assert_eq!(receipt.attempt, 1);
    assert_eq!(controller.snapshot().delivered, 1);
    assert_eq!(controller.snapshot().rejected, 1);
    assert_eq!(controller.snapshot().pending, 0);
}

#[test]
fn successful_completion_releases_the_event_payload_without_cloning_it() {
    let (producer, controller) = Producer::controlled();
    let payload: Rc<[u8]> = Rc::from(b"complete me".as_slice());
    let weak = Rc::downgrade(&payload);
    let receipt = accept(producer.publish(Event::new(7, payload)), &controller).unwrap();
    assert_eq!(receipt.event_id, 7);
    assert!(weak.upgrade().is_none());
    assert_eq!(controller.snapshot().cancelled, 0);
}

#[test]
fn public_error_source_is_the_exact_transport_cause() {
    let (producer, controller) = Producer::controlled();
    let error: PublishError =
        reject(producer.publish(event(7)), &controller, rejection()).unwrap_err();
    let source = std::error::Error::source(&error).unwrap();
    let cause = source.downcast_ref::<TransportError>().unwrap();
    assert!(core::ptr::eq(cause, error.cause()));
}
