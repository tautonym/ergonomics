use std::future::Future;
use std::pin::Pin;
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
        let waker = Waker::from(Arc::clone(&self.0));
        future.poll(&mut Context::from_waker(&waker))
    }

    pub(super) fn wakes(&self) -> usize {
        self.0 .0.load(Ordering::Relaxed)
    }
}

pub(super) struct SuspendOnce(bool);

impl SuspendOnce {
    pub(super) fn new() -> Self {
        Self(false)
    }
}

impl Future for SuspendOnce {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<()> {
        if self.0 {
            Poll::Ready(())
        } else {
            self.0 = true;
            context.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

pub(super) fn finish<F: Future>(future: F) -> F::Output {
    let probe = Probe::new();
    let mut future = std::pin::pin!(future);
    assert!(probe.poll(future.as_mut()).is_pending());
    assert_eq!(probe.wakes(), 1);
    match probe.poll(future.as_mut()) {
        Poll::Ready(value) => value,
        Poll::Pending => panic!("the scripted operation must complete on its second poll"),
    }
}
