use std::cell::Cell;
use std::future::Future;
use std::rc::Rc;

use super::support::{finish, SuspendOnce};

struct Payload {
    started: Rc<Cell<u8>>,
    values: Vec<String>,
}

#[ergonomics::method]
async fn produced(payload: Payload) -> impl DoubleEndedIterator<Item = String> + Send {
    payload.started.set(payload.started.get() + 1);
    SuspendOnce::new().await;
    payload.values.into_iter()
}

fn send<T: Send>(value: T) -> T {
    value
}

#[test]
fn a_local_native_async_body_can_produce_a_send_opaque_payload() {
    let started = Rc::new(Cell::new(0));
    let value = String::from("original");
    let pointer = value.as_ptr();
    let future = Payload {
        started: Rc::clone(&started),
        values: vec![value],
    }
    .produced();
    assert_eq!(started.get(), 0);
    let mut values = send(finish(future));
    assert_eq!(started.get(), 1);
    let output = values.next_back().unwrap();
    assert_eq!(output.as_ptr(), pointer);
}

#[ergonomics::method]
async fn borrowed(payload: &Payload) -> Option<impl DoubleEndedIterator<Item = &String> + '_> {
    SuspendOnce::new().await;
    Some(payload.values.iter())
}

#[test]
fn nested_async_payloads_borrow_the_original_values() {
    let payload = Payload {
        started: Rc::new(Cell::new(0)),
        values: vec!["first".into(), "last".into()],
    };
    let mut values = finish(payload.borrowed()).unwrap();
    assert!(std::ptr::eq(
        values.next_back().unwrap(),
        &payload.values[1]
    ));
    assert!(std::ptr::eq(values.next().unwrap(), &payload.values[0]));
}

struct Number(u8);

#[ergonomics::method]
async fn detached(number: &Number) -> impl Iterator<Item = u8> + 'static {
    let value = number.0;
    SuspendOnce::new().await;
    std::iter::once(value)
}

#[test]
fn an_explicit_static_payload_outlives_the_completed_receiver_borrow() {
    let values = {
        let number = Number(13);
        finish(number.detached())
    };
    assert_eq!(values.sum::<u8>(), 13);
}

#[ergonomics::method]
async fn composed(number: Number) -> impl Future<Output = u8> + Send {
    SuspendOnce::new().await;
    async move {
        SuspendOnce::new().await;
        number.0
    }
}

#[test]
fn a_future_returned_as_an_async_payload_remains_a_separate_authored_future() {
    let payload = send(finish(Number(17).composed()));
    assert_eq!(finish(payload), 17);
    assert_eq!(finish(finish(composed(Number(19)))), 19);
}
