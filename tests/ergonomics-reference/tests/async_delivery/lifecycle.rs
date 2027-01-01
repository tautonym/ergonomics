use super::*;

#[test]
fn creating_and_dropping_shared_futures_does_not_start_transport_work() {
    let (producer, controller) = Producer::controlled();
    let payload: Rc<[u8]> = Rc::from(b"never started".as_slice());
    let weak = Rc::downgrade(&payload);
    let future = producer.publish(Event::new(7, payload));
    assert_eq!(weak.strong_count(), 1);
    assert_eq!(controller.snapshot().started, 0);
    drop(future);
    assert!(weak.upgrade().is_none());
    assert_eq!(controller.snapshot().cancelled, 0);
    drop(publish(&producer, event(8)));
    assert_eq!(controller.snapshot().started, 0);
}

#[test]
fn consuming_future_releases_its_event_before_the_first_poll() {
    let (producer, controller) = Producer::controlled();
    let payload: Rc<[u8]> = Rc::from(b"owned capture".as_slice());
    let weak = Rc::downgrade(&payload);
    let future = producer.publish_once(Event::new(7, payload));
    assert_eq!(weak.strong_count(), 1);
    drop(future);
    assert!(weak.upgrade().is_none());
    assert_eq!(controller.snapshot().started, 0);
    assert!(!controller.accept_next());
}

#[test]
fn pending_cancellation_removes_the_request_and_drops_the_payload() {
    let (producer, controller) = Producer::controlled();
    let payload: Rc<[u8]> = Rc::from(b"cancel me".as_slice());
    let weak = Rc::downgrade(&payload);
    {
        let mut future = std::pin::pin!(producer.publish(Event::new(7, payload)));
        assert!(poll(future.as_mut(), Waker::noop()).is_pending());
        assert_eq!(controller.snapshot().pending, 1);
        assert_eq!(weak.strong_count(), 1);
    }
    assert!(weak.upgrade().is_none());
    assert_eq!(
        controller.snapshot(),
        Snapshot {
            started: 1,
            pending: 0,
            delivered: 0,
            rejected: 0,
            cancelled: 1,
        }
    );
    assert!(!controller.accept_next());
}

#[test]
fn accepted_but_unobserved_completion_is_still_cancelled_in_this_model() {
    let (producer, controller) = Producer::controlled();
    {
        let mut future = std::pin::pin!(producer.publish(event(7)));
        assert!(poll(future.as_mut(), Waker::noop()).is_pending());
        assert!(controller.accept_next());
        assert_eq!(controller.snapshot().pending, 1);
        assert_eq!(controller.snapshot().delivered, 0);
    }
    assert_eq!(controller.snapshot().cancelled, 1);
    assert_eq!(controller.snapshot().delivered, 0);
}

#[test]
fn polling_without_a_release_stays_pending_without_duplicate_requests() {
    let (producer, controller) = Producer::controlled();
    let mut future = std::pin::pin!(producer.publish(event(7)));
    assert!(poll(future.as_mut(), Waker::noop()).is_pending());
    assert!(poll(future.as_mut(), Waker::noop()).is_pending());
    assert_eq!(controller.snapshot().started, 1);
    assert_eq!(controller.snapshot().pending, 1);
    assert!(controller.accept_next());
    assert!(poll(future.as_mut(), Waker::noop()).is_ready());
}

#[test]
fn release_wakes_the_latest_registered_task_once() {
    let (producer, controller) = Producer::controlled();
    let (first, first_waker) = WakeCount::recorded();
    let (second, second_waker) = WakeCount::recorded();
    let mut future = std::pin::pin!(producer.publish(event(7)));
    assert!(poll(future.as_mut(), &first_waker).is_pending());
    assert!(poll(future.as_mut(), &second_waker).is_pending());
    assert!(controller.accept_next());
    assert!(!controller.accept_next());
    assert_eq!(first.count(), 0);
    assert_eq!(second.count(), 1);
    assert!(poll(future.as_mut(), &second_waker).is_ready());
}

#[test]
fn no_request_means_no_release_and_the_original_error_is_returned() {
    let (producer, controller) = Producer::controlled();
    let future = producer.publish(event(7));
    assert!(!controller.accept_next());
    let error = rejection();
    let address = error.reason.as_ptr();
    let returned = controller.reject_next(error).unwrap_err();
    assert_eq!(returned.reason.as_ptr(), address);
    assert_eq!(returned.code, 429);
    assert_eq!(controller.snapshot().started, 0);
    drop(future);
}

#[test]
fn cancellation_of_the_first_request_does_not_block_a_later_request() {
    let (producer, controller) = Producer::controlled();
    let mut second = std::pin::pin!(producer.publish(event(8)));
    {
        let mut first = std::pin::pin!(producer.publish(event(7)));
        assert!(poll(first.as_mut(), Waker::noop()).is_pending());
        assert!(poll(second.as_mut(), Waker::noop()).is_pending());
    }
    assert_eq!(controller.snapshot().cancelled, 1);
    assert!(controller.accept_next());
    let Poll::Ready(Ok(receipt)) = poll(second.as_mut(), Waker::noop()) else {
        panic!("the remaining request must be releasable");
    };
    assert_eq!(receipt.event_id, 8);
    assert_eq!(receipt.attempt, 2);
    assert_eq!(controller.snapshot().pending, 0);
}
