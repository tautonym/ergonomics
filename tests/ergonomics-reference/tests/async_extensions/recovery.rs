use core::task::Poll;

use ergonomics_reference::async_delivery::TransportError;
use ergonomics_reference::async_extensions::BatchPublishExt;
use ergonomics_reference::generic_delivery::{Client, ControlledTransport, Failure};

use super::support::{accept_all, ready, Probe};

#[test]
fn first_failure_returns_the_exact_remaining_suffix_and_error_for_explicit_retry() {
    let (transport, controller) = ControlledTransport::controlled();
    let client = Client::<_, 16>::new(&transport);
    let requests = [b"first".to_vec(), b"second".to_vec(), b"third".to_vec()];
    let probe = Probe::new();
    let report = {
        let mut future = std::pin::pin!(requests.publish_batch(&client));
        assert!(probe.poll(future.as_mut()).is_pending());
        assert!(controller.accept_next());
        assert!(probe.poll(future.as_mut()).is_pending());
        let cause = TransportError {
            code: 429,
            reason: String::from("temporarily busy"),
        };
        let reason_pointer = cause.reason.as_ptr();
        controller.reject_next(cause).unwrap();
        let Poll::Ready(report) = probe.poll(future.as_mut()) else {
            panic!("the first failure must finish the batch");
        };
        let Some(Failure::Transport(cause)) = &report.failure else {
            panic!("the controller supplied a transport failure");
        };
        assert_eq!(cause.code, 429);
        assert_eq!(cause.reason.as_ptr(), reason_pointer);
        report
    };
    assert_eq!(report.completed.len(), 1);
    assert_eq!(report.completed[0].event_id, 1);
    assert!(std::ptr::eq(report.remaining, &requests[1..]));
    assert_eq!(transport.calls(), 2);
    assert_eq!(controller.snapshot().delivered, 1);
    assert_eq!(controller.snapshot().rejected, 1);
    assert_eq!(controller.snapshot().pending, 0);

    let retry = accept_all(report.remaining.publish_batch(&client), &controller);
    assert_eq!(retry.completed.len(), 2);
    assert_eq!(retry.completed[0].payload_bytes, requests[1].len());
    assert_eq!(retry.completed[1].payload_bytes, requests[2].len());
    assert!(retry.remaining.is_empty());
    assert!(retry.failure.is_none());
    assert_eq!(transport.calls(), 4);
    assert_eq!(controller.snapshot().delivered, 3);
}

#[test]
fn oversized_first_request_preserves_the_entire_slice_without_a_send() {
    let (transport, controller) = ControlledTransport::controlled();
    let client = Client::<_, 4>::new(&transport);
    let requests = [b"large".as_slice(), b"next".as_slice()];
    let report = ready(requests.publish_batch(&client));
    assert!(report.completed.is_empty());
    assert!(std::ptr::eq(report.remaining, requests.as_slice()));
    assert_eq!(
        report.failure,
        Some(Failure::TooLarge {
            length: 5,
            limit: 4
        })
    );
    assert_eq!(transport.calls(), 0);
    assert_eq!(controller.snapshot().started, 0);
}

#[test]
fn later_size_rejection_retains_completed_receipts_without_sending_the_suffix() {
    let (transport, controller) = ControlledTransport::controlled();
    let client = Client::<_, 4>::new(&transport);
    let requests = [b"ok".as_slice(), b"large".as_slice(), b"last".as_slice()];
    let probe = Probe::new();
    let mut future = std::pin::pin!(requests.publish_batch(&client));
    assert!(probe.poll(future.as_mut()).is_pending());
    assert!(controller.accept_next());
    let Poll::Ready(report) = probe.poll(future.as_mut()) else {
        panic!("size rejection must not wait for transport work");
    };
    assert_eq!(report.completed.len(), 1);
    assert!(std::ptr::eq(report.remaining, &requests[1..]));
    assert_eq!(
        report.failure,
        Some(Failure::TooLarge {
            length: 5,
            limit: 4
        })
    );
    assert_eq!(transport.calls(), 1);
    assert_eq!(controller.snapshot().delivered, 1);
    assert_eq!(controller.snapshot().pending, 0);
}
