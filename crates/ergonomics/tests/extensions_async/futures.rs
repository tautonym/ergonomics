use std::cell::Cell;
use std::future::Future;
use std::rc::Rc;

use super::support::{finish, SuspendOnce};

#[ergonomics::extension(pub OwnedExt)]
impl u32 {
    async fn owned(self) -> u32 {
        SuspendOnce::new().await;
        self * 2
    }
}

fn send_static<F: Future + Send + 'static>(future: F) -> F {
    future
}

#[test]
fn a_concrete_implementation_preserves_its_native_send_and_static_future() {
    assert_eq!(finish(send_static(21_u32.owned())), 42);
    assert_eq!(finish(send_static(OwnedExt::owned(8_u32))), 16);
}

async fn through_trait<T: OwnedExt + Send + Sync>(value: T) -> u32 {
    value.owned().await
}

#[test]
fn generic_callers_can_await_without_requiring_a_send_promise_from_the_trait() {
    assert_eq!(finish(through_trait(19_u32)), 38);
}

#[ergonomics::extension(LocalExt)]
impl Rc<Cell<u8>> {
    async fn local(self) -> u8 {
        self.set(self.get() + 1);
        SuspendOnce::new().await;
        self.get()
    }
}

#[test]
fn local_futures_retain_rc_captures_without_send_or_sync_requirements() {
    let state = Rc::new(Cell::new(4));
    assert_eq!(finish(Rc::clone(&state).local()), 5);
    assert_eq!(state.get(), 5);
    assert_eq!(Rc::strong_count(&state), 1);
}

#[ergonomics::extension(CheckedTextExt)]
impl str {
    async fn checked<'call>(&'call self, expected: &str) -> Result<&'call str, &'call str> {
        SuspendOnce::new().await;
        if self == expected {
            Ok(self)
        } else {
            Err(self)
        }
    }
}

#[test]
fn async_result_preserves_the_exact_borrowed_success_and_error() {
    let text = String::from("original");
    let success = finish(text.as_str().checked("original")).unwrap();
    assert_eq!(success.as_ptr(), text.as_ptr());
    let error = finish(text.as_str().checked("different")).unwrap_err();
    assert_eq!(error.as_ptr(), text.as_ptr());
}
