use ergonomics_reference::lifecycle_handle::{Lifecycle, Phase, Stopped};
use std::future::Future;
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

#[test]
fn selected_methods_share_the_authored_state_machine() {
    let mut lifecycle = Lifecycle::new("worker");
    let status = lifecycle.status();
    let second = status.clone();
    assert_eq!(lifecycle.name(), "worker");
    assert_eq!(status.phase(), Phase::Starting);
    assert!(!status.is_ready());
    lifecycle.mark_ready().unwrap();
    assert!(second.is_ready());
    lifecycle.stop();
    assert_eq!(status.phase(), Phase::Stopped);
    assert_eq!(lifecycle.mark_ready(), Err(Stopped));
}

#[test]
fn waiting_is_lazy_and_stop_wakes_all_registered_handles() {
    let mut lifecycle = Lifecycle::new("worker");
    let status = lifecycle.status();
    let wake = Arc::new(WakeCount::default());
    let waker = Waker::from(wake.clone());
    let mut context = Context::from_waker(&waker);
    let first = status.stopped();
    let second = status.stopped();
    assert_eq!(status.waiting(), 0);
    let mut first = std::pin::pin!(first);
    let mut second = std::pin::pin!(second);
    assert!(first.as_mut().poll(&mut context).is_pending());
    assert!(second.as_mut().poll(&mut context).is_pending());
    assert_eq!(status.waiting(), 2);
    lifecycle.stop();
    assert_eq!(wake.0.load(Ordering::Relaxed), 2);
    assert_eq!(first.as_mut().poll(&mut context), Poll::Ready(()));
    assert_eq!(second.as_mut().poll(&mut context), Poll::Ready(()));
    assert_eq!(status.waiting(), 0);
    assert_eq!(status.cancelled_waits(), 0);
}

#[test]
fn cancellation_unregisters_only_the_dropped_wait_and_reuses_the_slot() {
    let mut lifecycle = Lifecycle::new("worker");
    let status = lifecycle.status();
    drop(status.stopped());
    assert_eq!(status.cancelled_waits(), 0);
    let mut context = Context::from_waker(Waker::noop());
    let mut kept = std::pin::pin!(status.stopped());
    assert!(kept.as_mut().poll(&mut context).is_pending());
    for _ in 0..3 {
        let mut cancelled = std::pin::pin!(status.stopped());
        assert!(cancelled.as_mut().poll(&mut context).is_pending());
        assert_eq!(status.waiting(), 2);
    }
    assert_eq!(status.waiting(), 1);
    assert_eq!(status.cancelled_waits(), 3);
    lifecycle.stop();
    assert_eq!(kept.as_mut().poll(&mut context), Poll::Ready(()));
}

#[test]
fn already_stopped_completes_immediately_and_future_is_send() {
    fn require_send<T: Send>(_: &T) {}
    let mut lifecycle = Lifecycle::new("worker");
    let status = lifecycle.status();
    lifecycle.stop();
    let future = status.stopped();
    require_send(&future);
    assert_eq!(
        std::pin::pin!(future).poll(&mut Context::from_waker(Waker::noop())),
        Poll::Ready(())
    );
    assert_eq!(status.waiting(), 0);
    assert_eq!(status.cancelled_waits(), 0);
}
