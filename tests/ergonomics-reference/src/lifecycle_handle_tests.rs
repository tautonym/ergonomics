use super::state::Shared;
use std::future::Future;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::task::{Context, Wake, Waker};

struct ReentrantDrop {
    shared: Arc<Shared>,
    observed: Arc<AtomicUsize>,
    wakes: Arc<AtomicUsize>,
}

impl Wake for ReentrantDrop {
    fn wake(self: Arc<Self>) {
        self.wakes.fetch_add(1, Ordering::SeqCst);
    }
}

impl Drop for ReentrantDrop {
    fn drop(&mut self) {
        let unlocked = self.shared.state.try_lock().is_ok();
        self.observed
            .store(if unlocked { 1 } else { 2 }, Ordering::SeqCst);
    }
}

#[test]
fn replaced_and_cancelled_wakers_drop_after_unlocking() {
    for replace in [false, true] {
        let shared = Arc::new(Shared::new());
        let observed = Arc::new(AtomicUsize::new(0));
        let wakes = Arc::new(AtomicUsize::new(0));
        {
            let mut future = std::pin::pin!(shared.stopped());
            let waker = Waker::from(Arc::new(ReentrantDrop {
                shared: shared.clone(),
                observed: observed.clone(),
                wakes: wakes.clone(),
            }));
            assert!(future
                .as_mut()
                .poll(&mut Context::from_waker(&waker))
                .is_pending());
            drop(waker);
            assert_eq!(observed.load(Ordering::SeqCst), 0);
            if replace {
                assert!(future
                    .as_mut()
                    .poll(&mut Context::from_waker(Waker::noop()))
                    .is_pending());
                assert_eq!(observed.load(Ordering::SeqCst), 1);
            }
        }
        assert_eq!(observed.load(Ordering::SeqCst), 1);
        assert_eq!(wakes.load(Ordering::SeqCst), 0);
    }
}
