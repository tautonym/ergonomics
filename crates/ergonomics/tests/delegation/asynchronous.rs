use super::async_support::{Probe, Wait};
use std::cell::Cell;
use std::future::Future;
use std::rc::Rc;
use std::task::Poll;

struct Backend {
    calls: Cell<usize>,
    value: u8,
    drops: Rc<Cell<usize>>,
}
impl Backend {
    fn ready(&self) -> Wait {
        self.calls.set(self.calls.get() + 1);
        Wait {
            polled: false,
            drops: self.drops.clone(),
        }
    }
    async fn advance(&mut self) -> &u8 {
        self.value += 1;
        self.ready().await;
        self.value += 1;
        &self.value
    }
    fn sendable(&self) -> impl Future<Output = u8> + Send + use<> {
        std::future::ready(self.value)
    }
}
struct Handle {
    inner: Backend,
}
#[ergonomics::delegate(to = inner)]
impl Handle {
    #[delegate(method = ready)]
    async fn stopped(&self);
    async fn advance(&mut self) -> &u8;
    fn sendable(&self) -> impl Future<Output = u8> + Send + use<>;
}
fn handle() -> Handle {
    Handle {
        inner: Backend {
            calls: Cell::new(0),
            value: 4,
            drops: Rc::new(Cell::new(0)),
        },
    }
}

#[test]
fn async_call_is_lazy_forwards_pending_and_constructs_the_target_future_once() {
    let handle = handle();
    let future = handle.stopped();
    assert_eq!(handle.inner.calls.get(), 0);
    let probe = Probe::new();
    let mut future = std::pin::pin!(future);
    assert!(probe.poll(future.as_mut()).is_pending());
    assert_eq!(probe.wakes(), 1);
    assert_eq!(handle.inner.calls.get(), 1);
    assert_eq!(probe.poll(future.as_mut()), Poll::Ready(()));
    assert_eq!(handle.inner.calls.get(), 1);
    assert_eq!(handle.inner.drops.get(), 1);
}

#[test]
fn cancellation_before_and_after_poll_has_ordinary_drop_behavior() {
    let handle = handle();
    drop(handle.stopped());
    assert_eq!(handle.inner.calls.get(), 0);
    assert_eq!(handle.inner.drops.get(), 0);
    {
        let mut future = std::pin::pin!(handle.stopped());
        assert!(Probe::new().poll(future.as_mut()).is_pending());
    }
    assert_eq!(handle.inner.calls.get(), 1);
    assert_eq!(handle.inner.drops.get(), 1);
}

#[test]
fn mutable_async_borrows_follow_polling_and_release_after_cancellation() {
    let mut handle = handle();
    {
        let mut future = std::pin::pin!(handle.advance());
        assert!(Probe::new().poll(future.as_mut()).is_pending());
    }
    assert_eq!(handle.inner.value, 5);
    let output = {
        let probe = Probe::new();
        let mut future = std::pin::pin!(handle.advance());
        assert!(probe.poll(future.as_mut()).is_pending());
        let Poll::Ready(value) = probe.poll(future.as_mut()) else {
            panic!("must complete")
        };
        assert_eq!(*value, 7);
        std::ptr::from_ref(value)
    };
    assert_eq!(output, std::ptr::from_ref(&handle.inner.value));
}

#[test]
fn ordinary_future_return_retains_explicit_send_without_capturing_the_wrapper() {
    fn require_send<T: Send>(_: &T) {}
    let handle = handle();
    let future = handle.sendable();
    require_send(&future);
    drop(handle);
    assert_eq!(Probe::new().poll(std::pin::pin!(future)), Poll::Ready(4));
}
