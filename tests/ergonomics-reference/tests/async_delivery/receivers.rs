use super::*;

#[test]
fn mutable_direct_and_generated_calls_borrow_the_stored_receipt() {
    let (mut direct, direct_control) = Producer::controlled();
    let (mut method, method_control) = Producer::controlled();
    let expected = accept(publish_and_remember(&mut direct, event(7)), &direct_control).unwrap();
    let actual = accept(method.publish_and_remember(event(7)), &method_control).unwrap();
    assert_eq!(actual, expected);
    let expected_address = core::ptr::from_ref(expected);
    let actual_address = core::ptr::from_ref(actual);
    assert_eq!(
        core::ptr::from_ref(direct.latest().unwrap()),
        expected_address
    );
    assert_eq!(
        core::ptr::from_ref(method.latest().unwrap()),
        actual_address
    );
}

#[test]
fn failed_mutable_delivery_preserves_the_previous_receipt() {
    let (mut producer, controller) = Producer::controlled();
    accept(producer.publish_and_remember(event(7)), &controller).unwrap();
    let error = reject(
        producer.publish_and_remember(event(8)),
        &controller,
        rejection(),
    )
    .unwrap_err();
    assert_eq!(error.event().id(), 8);
    assert_eq!(producer.latest().unwrap().event_id, 7);
    assert_eq!(controller.snapshot().delivered, 1);
    assert_eq!(controller.snapshot().rejected, 1);
}

#[test]
fn cancelled_mutable_delivery_releases_the_borrow_without_replacing_the_receipt() {
    let (mut producer, controller) = Producer::controlled();
    accept(producer.publish_and_remember(event(7)), &controller).unwrap();
    {
        let mut future = std::pin::pin!(producer.publish_and_remember(event(8)));
        assert!(poll(future.as_mut(), Waker::noop()).is_pending());
    }
    assert_eq!(producer.latest().unwrap().event_id, 7);
    let receipt = accept(producer.publish_and_remember(event(9)), &controller).unwrap();
    assert_eq!(receipt.event_id, 9);
    assert_eq!(controller.snapshot().cancelled, 1);
    assert_eq!(controller.snapshot().delivered, 2);
}

#[test]
fn unpolled_mutable_delivery_preserves_the_receipt_and_releases_its_borrow() {
    let (mut producer, controller) = Producer::controlled();
    accept(producer.publish_and_remember(event(7)), &controller).unwrap();
    drop(producer.publish_and_remember(event(8)));
    assert_eq!(producer.latest().unwrap().event_id, 7);
    assert_eq!(controller.snapshot().started, 1);
    assert_eq!(controller.snapshot().cancelled, 0);
}

#[test]
fn a_successful_mutable_delivery_replaces_the_previous_receipt() {
    let (mut producer, controller) = Producer::controlled();
    accept(producer.publish_and_remember(event(7)), &controller).unwrap();
    let receipt: &Receipt = accept(producer.publish_and_remember(event(8)), &controller).unwrap();
    assert_eq!(receipt.event_id, 8);
    assert_eq!(receipt.attempt, 2);
    assert_eq!(producer.latest().unwrap().event_id, 8);
}

#[test]
fn consuming_pending_cancellation_drops_the_captured_payload() {
    let (producer, controller) = Producer::controlled();
    let payload: Rc<[u8]> = Rc::from(b"owned pending".as_slice());
    let weak = Rc::downgrade(&payload);
    {
        let mut future = std::pin::pin!(producer.publish_once(Event::new(7, payload)));
        assert!(poll(future.as_mut(), Waker::noop()).is_pending());
        assert_eq!(weak.strong_count(), 1);
    }
    assert!(weak.upgrade().is_none());
    assert_eq!(controller.snapshot().cancelled, 1);
    assert_eq!(controller.snapshot().pending, 0);
}

#[test]
fn a_consuming_rejection_recovers_the_event_without_recovering_the_producer() {
    let (producer, controller) = Producer::controlled();
    let payload: Rc<[u8]> = Rc::from(b"recover me".as_slice());
    let weak = Rc::downgrade(&payload);
    let error = reject(
        producer.publish_once(Event::new(7, payload)),
        &controller,
        rejection(),
    )
    .unwrap_err();
    assert_eq!(weak.strong_count(), 1);
    let (event, cause) = error.into_parts();
    assert_eq!(event.id(), 7);
    assert_eq!(cause.code, 429);
    drop(event);
    assert!(weak.upgrade().is_none());
}
