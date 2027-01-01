use std::cell::Cell;
use std::future::Future;
use std::rc::Rc;

use super::support::{finish, SuspendOnce};

struct Message(String);

#[ergonomics::method]
fn delivered(message: Message) -> impl Future<Output = String> + Send + 'static {
    let value = message.0;
    async move {
        SuspendOnce::new().await;
        value
    }
}

fn send_static<T: Send + 'static>(value: T) -> T {
    value
}

#[test]
fn authored_future_capabilities_are_available_on_direct_and_method_calls() {
    let value = String::from("owned message");
    let pointer = value.as_ptr();
    let output = finish(send_static(Message(value).delivered()));
    assert_eq!(output.as_ptr(), pointer);
    assert_eq!(
        finish(send_static(delivered(Message("direct".into())))),
        "direct"
    );
}

struct Local(Rc<Cell<u8>>);

#[ergonomics::method]
fn advanced(local: Local) -> impl Future<Output = Rc<Cell<u8>>> {
    let state = local.0;
    async move {
        state.set(state.get() + 1);
        SuspendOnce::new().await;
        state
    }
}

#[test]
fn local_opaque_futures_preserve_original_rc_state() {
    let state = Rc::new(Cell::new(4));
    let output = finish(Local(Rc::clone(&state)).advanced());
    assert!(Rc::ptr_eq(&output, &state));
    assert_eq!(output.get(), 5);
}

#[ergonomics::method]
fn viewed(message: &Message) -> impl Future<Output = &str> + '_ {
    let view = message.0.as_str();
    async move {
        SuspendOnce::new().await;
        view
    }
}

#[test]
fn an_opaque_future_retains_its_authored_borrowed_output() {
    let message = Message("borrowed".into());
    let viewed = finish(message.viewed());
    assert!(std::ptr::eq(viewed, message.0.as_str()));
}
