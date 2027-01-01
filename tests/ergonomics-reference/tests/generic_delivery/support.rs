use core::future::Future;
use core::pin::Pin;
use core::task::{Context, Poll};
use std::cell::Cell;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::task::{Wake, Waker};

use ergonomics_reference::async_delivery::{Controller, TransportError};

#[derive(Default)]
struct Wakes(AtomicUsize);

impl Wake for Wakes {
    fn wake(self: Arc<Self>) {
        self.0.fetch_add(1, Ordering::Relaxed);
    }
}

pub(super) struct Probe(Arc<Wakes>);

impl Probe {
    pub(super) fn new() -> Self {
        Self(Arc::default())
    }

    pub(super) fn poll<F: Future>(&self, future: Pin<&mut F>) -> Poll<F::Output> {
        let waker = Waker::from(Arc::clone(&self.0));
        future.poll(&mut Context::from_waker(&waker))
    }

    pub(super) fn wakes(&self) -> usize {
        self.0 .0.load(Ordering::Relaxed)
    }
}

pub(super) fn ready<F: Future>(future: F) -> F::Output {
    let mut future = std::pin::pin!(future);
    match Probe::new().poll(future.as_mut()) {
        Poll::Ready(output) => output,
        Poll::Pending => panic!("this validation or test transport must be immediately ready"),
    }
}

pub(super) fn accept<F: Future>(future: F, controller: &Controller) -> F::Output {
    let probe = Probe::new();
    let mut future = std::pin::pin!(future);
    assert!(probe.poll(future.as_mut()).is_pending());
    assert_eq!(probe.wakes(), 0);
    assert!(controller.accept_next());
    assert_eq!(probe.wakes(), 1);
    match probe.poll(future.as_mut()) {
        Poll::Ready(output) => output,
        Poll::Pending => panic!("the released request must complete"),
    }
}

pub(super) fn reject<F: Future>(
    future: F,
    controller: &Controller,
    cause: TransportError,
) -> F::Output {
    let probe = Probe::new();
    let mut future = std::pin::pin!(future);
    assert!(probe.poll(future.as_mut()).is_pending());
    controller.reject_next(cause).unwrap();
    assert_eq!(probe.wakes(), 1);
    match probe.poll(future.as_mut()) {
        Poll::Ready(output) => output,
        Poll::Pending => panic!("the rejected request must complete"),
    }
}

pub(super) fn success<T, E>(result: Result<T, E>) -> T {
    match result {
        Ok(value) => value,
        Err(_) => panic!("expected success"),
    }
}

pub(super) struct Tracked {
    pub bytes: Vec<u8>,
    pub drops: Rc<Cell<usize>>,
}

impl AsRef<[u8]> for Tracked {
    fn as_ref(&self) -> &[u8] {
        &self.bytes
    }
}

impl Drop for Tracked {
    fn drop(&mut self) {
        self.drops.set(self.drops.get() + 1);
    }
}

pub(super) fn request(drops: &Rc<Cell<usize>>) -> Tracked {
    Tracked {
        bytes: b"order".to_vec(),
        drops: Rc::clone(drops),
    }
}
