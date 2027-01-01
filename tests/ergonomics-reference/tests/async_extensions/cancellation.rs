use std::cell::Cell;
use std::rc::Rc;

use ergonomics_reference::async_extensions::BatchPublishExt;
use ergonomics_reference::generic_delivery::{Client, ControlledTransport};

use super::support::Probe;

struct Request {
    bytes: Vec<u8>,
    reads: Rc<Cell<usize>>,
    drops: Rc<Cell<usize>>,
}

impl AsRef<[u8]> for Request {
    fn as_ref(&self) -> &[u8] {
        self.reads.set(self.reads.get() + 1);
        &self.bytes
    }
}

impl Drop for Request {
    fn drop(&mut self) {
        self.drops.set(self.drops.get() + 1);
    }
}

fn requests(reads: &Rc<Cell<usize>>, drops: &Rc<Cell<usize>>) -> [Request; 3] {
    std::array::from_fn(|index| Request {
        bytes: vec![index as u8],
        reads: Rc::clone(reads),
        drops: Rc::clone(drops),
    })
}

#[test]
fn dropping_before_poll_does_not_inspect_or_drop_borrowed_non_clone_requests() {
    let (transport, controller) = ControlledTransport::controlled();
    let client = Client::<_, 16>::new(&transport);
    let reads = Rc::new(Cell::new(0));
    let drops = Rc::new(Cell::new(0));
    let requests = requests(&reads, &drops);
    drop(requests.publish_batch(&client));
    assert_eq!(reads.get(), 0);
    assert_eq!(drops.get(), 0);
    assert_eq!(transport.calls(), 0);
    assert_eq!(controller.snapshot().started, 0);
    drop(requests);
    assert_eq!(drops.get(), 3);
}

#[test]
fn cancelling_a_later_send_preserves_input_and_prior_delivery_without_a_report() {
    let (transport, controller) = ControlledTransport::controlled();
    let client = Client::<_, 16>::new(&transport);
    let reads = Rc::new(Cell::new(0));
    let drops = Rc::new(Cell::new(0));
    let requests = requests(&reads, &drops);
    let pointers = requests.each_ref().map(|request| request.bytes.as_ptr());
    let probe = Probe::new();
    {
        let mut future = std::pin::pin!(requests.publish_batch(&client));
        assert!(probe.poll(future.as_mut()).is_pending());
        assert!(controller.accept_next());
        assert!(probe.poll(future.as_mut()).is_pending());
        assert_eq!(controller.snapshot().delivered, 1);
        assert_eq!(controller.snapshot().pending, 1);
    }
    assert_eq!(reads.get(), 2);
    assert_eq!(drops.get(), 0);
    assert_eq!(transport.calls(), 2);
    let snapshot = controller.snapshot();
    assert_eq!(snapshot.started, 2);
    assert_eq!(snapshot.delivered, 1);
    assert_eq!(snapshot.cancelled, 1);
    assert_eq!(snapshot.pending, 0);
    assert_eq!(snapshot.rejected, 0);
    assert_eq!(
        requests.each_ref().map(|request| request.bytes.as_ptr()),
        pointers
    );
    drop(requests);
    assert_eq!(drops.get(), 3);
}
