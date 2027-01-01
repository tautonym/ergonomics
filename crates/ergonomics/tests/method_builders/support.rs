use std::future::Future;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::task::{Context, Poll, Waker};

pub(super) struct Tracked {
    pub drops: Arc<AtomicUsize>,
}

impl Drop for Tracked {
    fn drop(&mut self) {
        self.drops.fetch_add(1, Ordering::SeqCst);
    }
}

pub(super) struct Converted {
    pub conversions: Arc<AtomicUsize>,
}

impl From<Converted> for String {
    fn from(value: Converted) -> Self {
        value.conversions.fetch_add(1, Ordering::SeqCst);
        String::from("converted")
    }
}

pub(super) fn ready<F: Future>(future: F) -> F::Output {
    match std::pin::pin!(future).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(value) => value,
        Poll::Pending => panic!("expected immediate completion"),
    }
}
