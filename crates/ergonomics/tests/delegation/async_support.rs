use std::cell::Cell;
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};

#[derive(Default)]
struct WakeCount(AtomicUsize);
impl Wake for WakeCount {
    fn wake(self: Arc<Self>) {
        self.0.fetch_add(1, Ordering::Relaxed);
    }
    fn wake_by_ref(self: &Arc<Self>) {
        self.0.fetch_add(1, Ordering::Relaxed);
    }
}
pub(super) struct Probe(Arc<WakeCount>);
impl Probe {
    pub(super) fn new() -> Self {
        Self(Arc::default())
    }
    pub(super) fn poll<F: Future>(&self, future: Pin<&mut F>) -> Poll<F::Output> {
        future.poll(&mut Context::from_waker(&Waker::from(self.0.clone())))
    }
    pub(super) fn wakes(&self) -> usize {
        self.0 .0.load(Ordering::Relaxed)
    }
}

pub(super) struct Wait {
    pub(super) polled: bool,
    pub(super) drops: Rc<Cell<usize>>,
}
impl Future for Wait {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.polled {
            Poll::Ready(())
        } else {
            self.polled = true;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}
impl Drop for Wait {
    fn drop(&mut self) {
        self.drops.set(self.drops.get() + 1);
    }
}
