use core::future::Future;
use core::pin::Pin;
use core::task::{Context, Poll};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::task::{Wake, Waker};

use ergonomics_reference::async_delivery::Controller;

#[derive(Default)]
struct WakeCount(AtomicUsize);

impl Wake for WakeCount {
    fn wake(self: Arc<Self>) {
        self.0.fetch_add(1, Ordering::Relaxed);
    }
}

pub(super) struct Probe(Arc<WakeCount>);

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
        Poll::Pending => panic!("this validation or local test transport must be ready"),
    }
}

pub(super) fn accept_all<F: Future>(future: F, controller: &Controller) -> F::Output {
    let probe = Probe::new();
    let mut future = std::pin::pin!(future);
    for _ in 0..8 {
        match probe.poll(future.as_mut()) {
            Poll::Ready(output) => return output,
            Poll::Pending => assert!(controller.accept_next()),
        }
    }
    panic!("the test batch must finish within its bounded request count");
}
