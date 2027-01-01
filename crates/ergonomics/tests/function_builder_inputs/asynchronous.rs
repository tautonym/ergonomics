use super::support::{ready, Converted, Gate};
use std::future::Future;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::task::{Context, Poll, Waker};

static DEFAULTS: AtomicUsize = AtomicUsize::new(0);
fn attempts() -> usize {
    DEFAULTS.fetch_add(1, Ordering::SeqCst);
    3
}

#[ergonomics::builder]
async fn deliver<T>(
    entries: Arc<AtomicUsize>,
    ready: impl Future<Output = ()>,
    value: impl Into<T>,
    #[builder(default = attempts())] attempts: usize,
) -> (T, usize) {
    entries.fetch_add(1, Ordering::SeqCst);
    ready.await;
    (value.into(), attempts)
}

#[ergonomics::builder]
async fn lookup<'data>(value: &'data str, name: impl AsRef<str>) -> Option<&'data str> {
    std::future::ready(()).await;
    (name.as_ref() == value).then_some(value)
}

#[ergonomics::builder]
async fn resolve<T>(future: impl Future<Output = T>) -> T {
    future.await
}

#[test]
fn defaults_conversion_and_cancellation_follow_async_polling() {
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
    drop(
        deliver_builder::<String>()
            .entries(entries.clone())
            .ready(make_gate())
            .value(make_value()),
    );
    assert_eq!(drops.load(Ordering::SeqCst), 1);
    assert_eq!(DEFAULTS.load(Ordering::SeqCst), 0);
    assert_eq!(conversions.load(Ordering::SeqCst), 0);
    assert_eq!(entries.load(Ordering::SeqCst), 0);

    drop(
        deliver_builder::<String>()
            .entries(entries.clone())
            .ready(make_gate())
            .value(make_value())
            .call(),
    );
    assert_eq!(drops.load(Ordering::SeqCst), 2);
    assert_eq!(DEFAULTS.load(Ordering::SeqCst), 0);
    assert_eq!(conversions.load(Ordering::SeqCst), 0);
    assert_eq!(entries.load(Ordering::SeqCst), 0);

    {
        let mut future = std::pin::pin!(deliver_builder::<String>()
            .entries(entries.clone())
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
    let future = deliver_builder::<String>()
        .entries(entries.clone())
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
    let text = String::from("events");
    let name = String::from("events");
    let result = ready(
        lookup_builder()
            .name(name.as_str())
            .value(text.as_str())
            .call(),
    )
    .unwrap();
    drop(name);
    assert!(std::ptr::eq(result, text.as_str()));
}

#[test]
fn local_future_inputs_do_not_gain_send_bounds() {
    let text = Rc::new(String::from("local"));
    let result = ready(
        resolve_builder::<Rc<String>>()
            .future(std::future::ready(text.clone()))
            .call(),
    );
    assert!(Rc::ptr_eq(&text, &result));
}
