use super::support::{Converted, Tracked};
use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::task::{Context, Poll, Waker};

pub(super) struct PendingOnce(pub Arc<AtomicUsize>);
impl Future for PendingOnce {
    type Output = ();
    fn poll(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<()> {
        if self.0.fetch_add(1, Ordering::SeqCst) == 0 {
            context.waker().wake_by_ref();
            Poll::Pending
        } else {
            Poll::Ready(())
        }
    }
}

static DEFAULTS: AtomicUsize = AtomicUsize::new(0);
fn attempts() -> usize {
    DEFAULTS.fetch_add(1, Ordering::SeqCst);
    3
}

struct Sender {
    token: Tracked,
    entries: Arc<AtomicUsize>,
}
#[ergonomics::builder]
impl Sender {
    #[builder]
    async fn deliver(
        self,
        item: Tracked,
        gate: PendingOnce,
        #[builder(into)] label: String,
        #[builder(default = attempts())] attempts: usize,
    ) -> (Tracked, Tracked, String, usize) {
        self.entries.fetch_add(1, Ordering::SeqCst);
        gate.await;
        (self.token, item, label, attempts)
    }
}

#[test]
fn async_defaults_body_and_drop_follow_actual_polling() {
    DEFAULTS.store(0, Ordering::SeqCst);
    let drops = Arc::new(AtomicUsize::new(0));
    let entries = Arc::new(AtomicUsize::new(0));
    let make = || Sender {
        token: Tracked {
            drops: drops.clone(),
        },
        entries: entries.clone(),
    };
    let item = || Tracked {
        drops: drops.clone(),
    };

    drop(make().deliver_builder().item(item()));
    assert_eq!(drops.load(Ordering::SeqCst), 2);
    assert_eq!(DEFAULTS.load(Ordering::SeqCst), 0);
    assert_eq!(entries.load(Ordering::SeqCst), 0);

    let polls = Arc::new(AtomicUsize::new(0));
    let future = make()
        .deliver_builder()
        .item(item())
        .gate(PendingOnce(polls.clone()))
        .label("unpolled")
        .call();
    drop(future);
    assert_eq!(drops.load(Ordering::SeqCst), 4);
    assert_eq!(DEFAULTS.load(Ordering::SeqCst), 0);
    assert_eq!(polls.load(Ordering::SeqCst), 0);

    {
        let mut future = std::pin::pin!(make()
            .deliver_builder()
            .item(item())
            .gate(PendingOnce(polls.clone()))
            .label("cancelled")
            .call());
        assert!(future
            .as_mut()
            .poll(&mut Context::from_waker(Waker::noop()))
            .is_pending());
        assert_eq!(DEFAULTS.load(Ordering::SeqCst), 1);
        assert_eq!(entries.load(Ordering::SeqCst), 1);
    }
    assert_eq!(drops.load(Ordering::SeqCst), 6);

    let conversions = Arc::new(AtomicUsize::new(0));
    let polls = Arc::new(AtomicUsize::new(0));
    let builder = make()
        .deliver_builder()
        .item(item())
        .gate(PendingOnce(polls.clone()))
        .label(Converted {
            conversions: conversions.clone(),
        });
    assert_eq!(conversions.load(Ordering::SeqCst), 1);
    let future = builder.call();
    fn require_send<T: Send>(_: &T) {}
    require_send(&future);
    assert_eq!(DEFAULTS.load(Ordering::SeqCst), 1);
    assert_eq!(entries.load(Ordering::SeqCst), 1);
    let mut future = std::pin::pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    assert!(future.as_mut().poll(&mut context).is_pending());
    assert_eq!(DEFAULTS.load(Ordering::SeqCst), 2);
    let Poll::Ready(output) = future.as_mut().poll(&mut context) else {
        panic!("second poll must finish")
    };
    assert_eq!((output.2.as_str(), output.3), ("converted", 3));
    assert_eq!(polls.load(Ordering::SeqCst), 2);
    assert_eq!(DEFAULTS.load(Ordering::SeqCst), 2);
    assert_eq!(entries.load(Ordering::SeqCst), 2);
    assert_eq!(conversions.load(Ordering::SeqCst), 1);
    assert_eq!(drops.load(Ordering::SeqCst), 6);
    drop(output);
    assert_eq!(drops.load(Ordering::SeqCst), 8);
}
