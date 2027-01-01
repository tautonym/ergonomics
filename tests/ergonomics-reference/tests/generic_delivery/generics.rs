use core::convert::Infallible;
use core::future::{ready as completed, Future};
use std::cell::Cell;
use std::rc::Rc;

use ergonomics_reference::generic_delivery::{Client, ControlledTransport, Failure, Transport};

use super::support::{accept, ready, request, success};

struct Bytes<T: ?Sized>(T);

impl Transport for Bytes<[u8]> {
    type Receipt = usize;
    type Error = Infallible;

    fn send<'call>(
        &'call self,
        payload: &'call [u8],
    ) -> impl Future<Output = Result<Self::Receipt, Self::Error>> + 'call {
        completed(Ok(self.0.len() + payload.len()))
    }
}

static BACKING: Bytes<[u8; 3]> = Bytes([1, 2, 3]);
const BORROWED: &Bytes<[u8]> = &BACKING;
const CAPACITY: usize = Client::<Bytes<[u8]>, 8>::new(BORROWED).capacity();
const TRANSPORT: &Bytes<[u8]> = Client::<Bytes<[u8]>, 8>::new(BORROWED).transport();

#[test]
fn unsized_transport_const_methods_and_distinct_receipt_type_are_supported() {
    assert_eq!(CAPACITY, 8);
    assert!(std::ptr::eq(TRANSPORT, BORROWED));
    let client = Client::<Bytes<[u8]>, 8>::new(BORROWED);
    let receipt: usize = success(ready(client.publish(b"ab".as_slice())));
    assert_eq!(receipt, 5);
    assert!(std::ptr::eq(client.into_transport(), BORROWED));
}

struct Borrowing<'message>(&'message str);

impl<'message> Transport for Borrowing<'message> {
    type Receipt = &'message str;
    type Error = &'message str;

    fn send<'call>(
        &'call self,
        payload: &'call [u8],
    ) -> impl Future<Output = Result<Self::Receipt, Self::Error>> + 'call {
        completed(if payload == b"reject" {
            Err(self.0)
        } else {
            Ok(self.0)
        })
    }
}

#[test]
fn associated_receipt_can_borrow_data_beyond_the_short_client_and_transport_scope() {
    let message = String::from("accepted locally");
    let receipt = {
        let transport = Borrowing(&message);
        let client = Client::<_, 16>::new(&transport);
        success(ready(client.publish(b"order".as_slice())))
    };
    assert!(std::ptr::eq(receipt, message.as_str()));
}

#[test]
fn associated_error_needs_no_static_or_standard_error_bound() {
    let message = String::from("temporarily unavailable");
    let rejection = {
        let transport = Borrowing(&message);
        let client = Client::<_, 16>::new(&transport);
        ready(client.publish(b"reject".to_vec())).unwrap_err()
    };
    let (request, Failure::Transport(cause)) = rejection.into_parts() else {
        panic!("expected the selected borrowed transport error");
    };
    assert_eq!(request, b"reject");
    assert!(std::ptr::eq(cause, message.as_str()));
}

#[test]
fn generic_request_and_transport_need_neither_clone_debug_nor_send() {
    let (transport, controller) = ControlledTransport::controlled();
    let client = Client::<_, 16>::new(&transport);
    let drops = Rc::new(Cell::new(0));
    let receipt = success(accept(client.publish(request(&drops)), &controller));
    assert_eq!(receipt.payload_bytes, 5);
    assert_eq!(drops.get(), 1);
}
