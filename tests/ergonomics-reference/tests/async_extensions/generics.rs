use std::cell::Cell;
use std::convert::Infallible;
use std::rc::Rc;

use ergonomics_reference::async_extensions::BatchPublishExt;
use ergonomics_reference::generic_delivery::{Client, Failure, Transport};

use super::support::ready;

struct Request<'data>(&'data [u8]);

impl AsRef<[u8]> for Request<'_> {
    fn as_ref(&self) -> &[u8] {
        self.0
    }
}

struct Receipt<'data>(&'data str);
struct Rejection<'data>(&'data str);

struct BorrowedTransport<'data> {
    receipt: &'data str,
    reason: &'data str,
    calls: Rc<Cell<usize>>,
}

impl<'data> Transport for BorrowedTransport<'data> {
    type Receipt = Receipt<'data>;
    type Error = Rejection<'data>;

    async fn send<'call>(&'call self, payload: &'call [u8]) -> Result<Self::Receipt, Self::Error> {
        self.calls.set(self.calls.get() + 1);
        if payload == b"reject" {
            Err(Rejection(self.reason))
        } else {
            Ok(Receipt(self.receipt))
        }
    }
}

#[test]
fn local_transport_accepts_non_clone_requests_and_borrowed_non_debug_results() {
    let receipt = String::from("receipt owned by the caller");
    let reason = String::from("reason owned by the caller");
    let calls = Rc::new(Cell::new(0));
    let transport = BorrowedTransport {
        receipt: &receipt,
        reason: &reason,
        calls: Rc::clone(&calls),
    };
    let client = Client::<_, 16>::new(&transport);
    let input = String::from("order");
    let requests = [
        Request(input.as_bytes()),
        Request(b"reject"),
        Request(b"later"),
    ];
    let report = ready(requests.publish_batch(&client));
    assert_eq!(report.completed.len(), 1);
    assert!(std::ptr::eq(report.completed[0].0, receipt.as_str()));
    assert!(std::ptr::eq(report.remaining, &requests[1..]));
    let Some(Failure::Transport(rejection)) = report.failure else {
        panic!("the second request must preserve the borrowed transport error");
    };
    assert!(std::ptr::eq(rejection.0, reason.as_str()));
    assert_eq!(calls.get(), 2);
}

struct ByteTransport<T: ?Sized>(T);

impl Transport for ByteTransport<[u8]> {
    type Receipt = usize;
    type Error = Infallible;

    async fn send<'call>(&'call self, payload: &'call [u8]) -> Result<Self::Receipt, Self::Error> {
        Ok(self.0.len() + payload.len())
    }
}

#[test]
fn an_unsized_transport_and_const_client_limit_remain_inferred_at_the_call() {
    let storage = ByteTransport([1_u8, 2, 3]);
    let transport: &ByteTransport<[u8]> = &storage;
    let client = Client::<_, 2>::new(transport);
    let requests = [b"a".as_slice(), b"bc".as_slice()];
    let report = ready(requests.publish_batch(&client));
    assert_eq!(report.completed, [4, 5]);
    assert!(report.remaining.is_empty());
    assert!(report.failure.is_none());
}
