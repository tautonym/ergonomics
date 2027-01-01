use super::{ready, CountedText, MoveOnly};
use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::task::{Context, Poll, Waker};

struct PendingOnce {
    polls: Arc<AtomicUsize>,
}

impl Future for PendingOnce {
    type Output = ();

    fn poll(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Self::Output> {
        if self.polls.fetch_add(1, Ordering::SeqCst) == 0 {
            context.waker().wake_by_ref();
            Poll::Pending
        } else {
            Poll::Ready(())
        }
    }
}

static FUTURE_DEFAULTS: AtomicUsize = AtomicUsize::new(0);
static FUTURE_BODIES: AtomicUsize = AtomicUsize::new(0);
static FUTURE_POLLS: AtomicUsize = AtomicUsize::new(0);

fn future_default() -> u8 {
    FUTURE_DEFAULTS.fetch_add(1, Ordering::SeqCst);
    9
}

#[ergonomics::builder]
fn make_future(#[builder(default = future_default())] value: u8) -> impl Future<Output = u8> {
    FUTURE_BODIES.fetch_add(1, Ordering::SeqCst);
    async move {
        FUTURE_POLLS.fetch_add(1, Ordering::SeqCst);
        value
    }
}

#[test]
fn ordinary_functions_returning_futures_keep_eager_call_semantics() {
    FUTURE_DEFAULTS.store(0, Ordering::SeqCst);
    FUTURE_BODIES.store(0, Ordering::SeqCst);
    FUTURE_POLLS.store(0, Ordering::SeqCst);
    let builder = make_future_builder();
    assert_eq!(FUTURE_DEFAULTS.load(Ordering::SeqCst), 0);
    assert_eq!(FUTURE_BODIES.load(Ordering::SeqCst), 0);

    let future = builder.call();
    assert_eq!(FUTURE_DEFAULTS.load(Ordering::SeqCst), 1);
    assert_eq!(FUTURE_BODIES.load(Ordering::SeqCst), 1);
    assert_eq!(FUTURE_POLLS.load(Ordering::SeqCst), 0);
    assert_eq!(ready(future), 9);
    assert_eq!(FUTURE_POLLS.load(Ordering::SeqCst), 1);
}

static ASYNC_DEFAULTS: AtomicUsize = AtomicUsize::new(0);
static ASYNC_ENTRIES: AtomicUsize = AtomicUsize::new(0);

fn async_default() -> u8 {
    ASYNC_DEFAULTS.fetch_add(1, Ordering::SeqCst);
    3
}

#[ergonomics::builder]
async fn async_delivery(
    token: MoveOnly,
    polls: Arc<AtomicUsize>,
    #[builder(into)] label: String,
    #[builder(default = async_default())] attempts: u8,
) -> (MoveOnly, String, u8) {
    ASYNC_ENTRIES.fetch_add(1, Ordering::SeqCst);
    PendingOnce { polls }.await;
    (token, label, attempts)
}

#[test]
fn async_call_is_lazy_and_does_not_repeat_defaults_when_resumed() {
    ASYNC_DEFAULTS.store(0, Ordering::SeqCst);
    ASYNC_ENTRIES.store(0, Ordering::SeqCst);
    let drops = Arc::new(AtomicUsize::new(0));
    let conversions = Arc::new(AtomicUsize::new(0));
    let polls = Arc::new(AtomicUsize::new(0));
    let builder = async_delivery_builder()
        .token(MoveOnly {
            drops: Arc::clone(&drops),
        })
        .polls(Arc::clone(&polls))
        .label(CountedText {
            text: "audit",
            conversions: Arc::clone(&conversions),
        });
    assert_eq!(conversions.load(Ordering::SeqCst), 1);
    assert_eq!(ASYNC_DEFAULTS.load(Ordering::SeqCst), 0);

    let future = builder.call();
    fn assert_send<T: Send>(_: &T) {}
    assert_send(&future);
    assert_eq!(ASYNC_DEFAULTS.load(Ordering::SeqCst), 0);
    assert_eq!(ASYNC_ENTRIES.load(Ordering::SeqCst), 0);
    let mut future = std::pin::pin!(future);
    let mut context = Context::from_waker(Waker::noop());

    assert!(future.as_mut().poll(&mut context).is_pending());
    assert_eq!(ASYNC_DEFAULTS.load(Ordering::SeqCst), 1);
    assert_eq!(ASYNC_ENTRIES.load(Ordering::SeqCst), 1);
    assert_eq!(drops.load(Ordering::SeqCst), 0);
    let Poll::Ready(output) = future.as_mut().poll(&mut context) else {
        panic!("second poll should complete");
    };
    assert_eq!((output.1.as_str(), output.2), ("audit", 3));
    assert_eq!(polls.load(Ordering::SeqCst), 2);
    assert_eq!(ASYNC_DEFAULTS.load(Ordering::SeqCst), 1);
    assert_eq!(ASYNC_ENTRIES.load(Ordering::SeqCst), 1);
    assert_eq!(conversions.load(Ordering::SeqCst), 1);
    drop(output);
    assert_eq!(drops.load(Ordering::SeqCst), 1);
}

static CANCEL_DEFAULTS: AtomicUsize = AtomicUsize::new(0);

fn cancel_default() -> usize {
    CANCEL_DEFAULTS.fetch_add(1, Ordering::SeqCst);
    5
}

#[ergonomics::builder]
async fn cancelled_delivery(
    value: MoveOnly,
    #[builder(default = cancel_default())] attempts: usize,
) -> (MoveOnly, usize) {
    std::future::pending::<()>().await;
    (value, attempts)
}

#[test]
fn dropping_unpolled_and_pending_calls_releases_owned_inputs() {
    CANCEL_DEFAULTS.store(0, Ordering::SeqCst);
    let drops = Arc::new(AtomicUsize::new(0));
    let unpolled = cancelled_delivery_builder()
        .value(MoveOnly {
            drops: Arc::clone(&drops),
        })
        .call();
    drop(unpolled);
    assert_eq!(CANCEL_DEFAULTS.load(Ordering::SeqCst), 0);
    assert_eq!(drops.load(Ordering::SeqCst), 1);

    {
        let pending = cancelled_delivery_builder()
            .value(MoveOnly {
                drops: Arc::clone(&drops),
            })
            .call();
        let mut pending = std::pin::pin!(pending);
        let mut context = Context::from_waker(Waker::noop());
        assert!(pending.as_mut().poll(&mut context).is_pending());
        assert_eq!(CANCEL_DEFAULTS.load(Ordering::SeqCst), 1);
        assert_eq!(drops.load(Ordering::SeqCst), 1);
    }
    assert_eq!(drops.load(Ordering::SeqCst), 2);
}

#[ergonomics::builder]
async fn select<'a, T, const N: usize>(
    values: &'a [T; N],
    #[builder(default = 0)] index: usize,
) -> &'a T {
    &values[index]
}

#[test]
fn async_named_calls_preserve_generic_borrowed_outputs() {
    let values = [String::from("first"), String::from("second")];
    let output = ready(select_builder().values(&values).index(1).call());
    assert!(std::ptr::eq(output, &values[1]));
    assert_eq!(ready(select(&values, 0)), "first");
}

#[ergonomics::builder]
async fn resolve<F, T>(future: F) -> T
where
    F: Future<Output = T>,
{
    future.await
}

#[test]
fn future_inputs_are_named_generics_without_boxing_requirements() {
    assert_eq!(
        ready(resolve_builder().future(std::future::ready(42)).call()),
        42
    );
}
