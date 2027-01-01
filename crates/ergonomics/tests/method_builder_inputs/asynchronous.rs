use super::support::{ready, Converted, Gate};
use std::future::Future;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::task::{Context, Poll, Waker};

static DEFAULTS: AtomicUsize = AtomicUsize::new(0);
fn attempts() -> usize {
    DEFAULTS.fetch_add(1, Ordering::SeqCst);
    3
}

struct Sender {
    entries: Arc<AtomicUsize>,
    name: String,
}

#[ergonomics::builder]
impl Sender {
    #[builder]
    async fn deliver<T>(
        &mut self,
        ready: impl Future<Output = ()>,
        value: impl Into<T>,
        #[builder(default = attempts())] attempts: usize,
    ) -> (T, usize) {
        self.entries.fetch_add(1, Ordering::SeqCst);
        ready.await;
        (value.into(), attempts)
    }

    #[builder]
    async fn lookup(&self, name: impl AsRef<str>) -> Option<&str> {
        std::future::ready(()).await;
        (name.as_ref() == self.name).then_some(self.name.as_str())
    }
}

#[test]
fn async_defaults_conversion_and_cancellation_follow_polling() {
    DEFAULTS.store(0, Ordering::SeqCst);
    let entries = Arc::new(AtomicUsize::new(0));
    let conversions = Arc::new(AtomicUsize::new(0));
    let drops = Arc::new(AtomicUsize::new(0));
    let make_value = || Converted {
        conversions: conversions.clone(),
        value: "message".into(),
    };
    let make_gate = || Gate {
        polls: Arc::new(AtomicUsize::new(0)),
        drops: drops.clone(),
    };
    let mut sender = Sender {
        entries: entries.clone(),
        name: "events".into(),
    };

    drop(
        sender
            .deliver_builder::<String>()
            .ready(make_gate())
            .value(make_value()),
    );
    assert_eq!(drops.load(Ordering::SeqCst), 1);
    assert_eq!(DEFAULTS.load(Ordering::SeqCst), 0);
    assert_eq!(conversions.load(Ordering::SeqCst), 0);
    assert_eq!(entries.load(Ordering::SeqCst), 0);

    drop(
        sender
            .deliver_builder::<String>()
            .ready(make_gate())
            .value(make_value())
            .call(),
    );
    assert_eq!(drops.load(Ordering::SeqCst), 2);
    assert_eq!(DEFAULTS.load(Ordering::SeqCst), 0);
    assert_eq!(conversions.load(Ordering::SeqCst), 0);
    assert_eq!(entries.load(Ordering::SeqCst), 0);

    {
        let mut future = std::pin::pin!(sender
            .deliver_builder::<String>()
            .ready(make_gate())
            .value(make_value())
            .call());
        assert!(future
            .as_mut()
            .poll(&mut Context::from_waker(Waker::noop()))
            .is_pending());
        assert_eq!(DEFAULTS.load(Ordering::SeqCst), 1);
        assert_eq!(conversions.load(Ordering::SeqCst), 0);
        assert_eq!(entries.load(Ordering::SeqCst), 1);
    }
    assert_eq!(drops.load(Ordering::SeqCst), 3);

    let gate = make_gate();
    let polls = gate.polls.clone();
    let future = sender
        .deliver_builder::<String>()
        .ready(gate)
        .value(make_value())
        .call();
    fn require_send<T: Send>(_: &T) {}
    require_send(&future);
    let mut future = std::pin::pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    assert!(future.as_mut().poll(&mut context).is_pending());
    let Poll::Ready(output) = future.as_mut().poll(&mut context) else {
        panic!("second poll must finish")
    };
    assert_eq!(output, (String::from("message"), 3));
    assert_eq!(polls.load(Ordering::SeqCst), 2);
    assert_eq!(DEFAULTS.load(Ordering::SeqCst), 2);
    assert_eq!(conversions.load(Ordering::SeqCst), 1);
    assert_eq!(entries.load(Ordering::SeqCst), 2);
    assert_eq!(drops.load(Ordering::SeqCst), 4);
}

#[test]
fn async_borrowed_output_releases_the_anonymous_search_input() {
    let sender = Sender {
        entries: Arc::new(AtomicUsize::new(0)),
        name: "events".into(),
    };
    let name = String::from("events");
    let found = ready(sender.lookup_builder().name(name.as_str()).call()).unwrap();
    drop(name);
    assert!(std::ptr::eq(found, sender.name.as_str()));
}
