use core::task::Poll;

use ergonomics_reference::async_extensions::BatchPublishExt;
use ergonomics_reference::generic_delivery::{Client, ControlledTransport};

use super::support::{accept_all, ready, Probe};

#[test]
fn creation_is_lazy_and_each_wakeup_advances_only_one_serial_send() {
    let (transport, controller) = ControlledTransport::controlled();
    let client = Client::<_, 16>::new(&transport);
    let requests = [b"first".as_slice(), b"second".as_slice()];
    let probe = Probe::new();
    let mut future = std::pin::pin!(requests.publish_batch(&client));
    assert_eq!(transport.calls(), 0);
    assert_eq!(controller.snapshot().started, 0);

    assert!(probe.poll(future.as_mut()).is_pending());
    assert!(probe.poll(future.as_mut()).is_pending());
    assert_eq!(transport.calls(), 1);
    assert_eq!(controller.snapshot().pending, 1);
    assert_eq!(probe.wakes(), 0);

    assert!(controller.accept_next());
    assert_eq!(probe.wakes(), 1);
    assert!(probe.poll(future.as_mut()).is_pending());
    assert_eq!(transport.calls(), 2);
    assert_eq!(controller.snapshot().delivered, 1);
    assert_eq!(controller.snapshot().pending, 1);

    assert!(controller.accept_next());
    assert_eq!(probe.wakes(), 2);
    let Poll::Ready(report) = probe.poll(future.as_mut()) else {
        panic!("both accepted requests must complete the batch");
    };
    assert_eq!(report.completed.len(), 2);
    assert_eq!(report.completed[0].payload_bytes, 5);
    assert_eq!(report.completed[1].payload_bytes, 6);
    assert_eq!(report.completed[0].event_id, 1);
    assert_eq!(report.completed[1].event_id, 2);
    assert!(report.remaining.is_empty());
    assert!(report.failure.is_none());
    assert_eq!(controller.snapshot().delivered, 2);
    assert_eq!(controller.snapshot().pending, 0);
}

#[test]
fn an_empty_batch_finishes_without_entering_the_transport() {
    let (transport, controller) = ControlledTransport::controlled();
    let client = Client::<_, 16>::new(&transport);
    let requests: [&[u8]; 0] = [];
    let report = ready(requests.publish_batch(&client));
    assert!(report.completed.is_empty());
    assert!(report.remaining.is_empty());
    assert!(report.failure.is_none());
    assert_eq!(transport.calls(), 0);
    assert_eq!(controller.snapshot().started, 0);
}

#[test]
fn explicit_trait_qualification_uses_the_foreign_slice_implementation() {
    let (transport, controller) = ControlledTransport::controlled();
    let client = Client::<_, 16>::new(&transport);
    let requests = [b"order".as_slice()];
    let report = accept_all(
        BatchPublishExt::publish_batch(requests.as_slice(), &client),
        &controller,
    );
    assert_eq!(report.completed.len(), 1);
    assert_eq!(report.completed[0].payload_bytes, 5);
    assert!(report.failure.is_none());
}
