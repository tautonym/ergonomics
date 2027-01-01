use std::cell::Cell;
use std::future::Future;
use std::rc::Rc;

use super::support::{finish, Probe, SuspendOnce};

#[ergonomics::extension(pub SendJobExt)]
impl u8 {
    fn job(self) -> impl Future<Output = u8> + Send + 'static {
        let value = self * 2;
        async move {
            SuspendOnce::new().await;
            value
        }
    }
}

impl SendJobExt for Rc<Cell<u8>> {
    fn job(self) -> impl Future<Output = u8> + Send + 'static {
        let value = self.get();
        async move {
            SuspendOnce::new().await;
            value
        }
    }
}

fn generic<S: SendJobExt>(source: S) -> impl Future<Output = u8> + Send + 'static {
    source.job()
}

fn send_static<F: Future + Send + 'static>(future: F) -> F {
    future
}

#[test]
fn authored_send_future_bounds_are_available_to_generic_callers() {
    assert_eq!(finish(send_static(generic(7_u8))), 14);
    let local_owner = Rc::new(Cell::new(11));
    assert_eq!(finish(send_static(generic(local_owner))), 11);
}

#[ergonomics::extension(LocalExt)]
impl Rc<Cell<u8>> {
    fn local(self) -> impl Future<Output = u8> {
        let next = self.get() + 1;
        async move {
            self.set(next);
            SuspendOnce::new().await;
            self.get()
        }
    }
}

#[test]
fn ordinary_opaque_futures_can_retain_non_send_state() {
    let state = Rc::new(Cell::new(4));
    assert_eq!(finish(Rc::clone(&state).local()), 5);
    assert_eq!(state.get(), 5);
    assert_eq!(Rc::strong_count(&state), 1);
}

#[ergonomics::extension(BorrowedExt)]
impl str {
    fn viewed(&self) -> impl Future<Output = &str> + '_ {
        let pause = SuspendOnce::new();
        async move {
            pause.await;
            self
        }
    }
}

#[test]
fn authored_future_output_lifetimes_preserve_the_original_borrow() {
    let text = String::from("original");
    let output = finish(text.as_str().viewed());
    assert!(std::ptr::eq(output, text.as_str()));
}

#[ergonomics::extension(MutationExt)]
impl Vec<u8> {
    fn append(&mut self, value: u8) -> impl Future<Output = ()> + '_ {
        let next = value + 1;
        async move {
            self.push(value);
            SuspendOnce::new().await;
            self.push(next);
        }
    }
}

#[test]
fn cancelling_an_opaque_mutation_future_releases_its_borrow_without_rollback() {
    let mut values = vec![1];
    {
        let mut future = std::pin::pin!(MutationExt::append(&mut values, 4));
        assert!(Probe::new().poll(future.as_mut()).is_pending());
    }
    values.push(9);
    assert_eq!(values, [1, 4, 9]);
}
