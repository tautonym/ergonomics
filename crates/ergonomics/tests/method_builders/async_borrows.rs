use super::asynchronous::PendingOnce;
use super::support::ready;
use std::future::Future;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::task::{Context, Waker};

struct Journal {
    started: usize,
    total: usize,
    text: String,
}

#[ergonomics::builder]
impl Journal {
    #[builder]
    async fn commit(&mut self, gate: PendingOnce, amount: usize) -> usize {
        self.started += 1;
        gate.await;
        self.total += amount;
        self.total
    }

    #[builder]
    async fn text(&self, #[builder(default = 0)] start: usize) -> &str {
        std::future::ready(()).await;
        &self.text[start..]
    }
}

#[test]
fn dropping_a_pending_mutable_call_releases_the_borrow_without_undoing_effects() {
    let mut journal = Journal {
        started: 0,
        total: 2,
        text: String::from("journal"),
    };
    let polls = Arc::new(AtomicUsize::new(0));
    drop(
        journal
            .commit_builder()
            .gate(PendingOnce(polls.clone()))
            .amount(10)
            .call(),
    );
    assert_eq!((journal.started, journal.total), (0, 2));
    {
        let mut pending = std::pin::pin!(journal
            .commit_builder()
            .gate(PendingOnce(polls.clone()))
            .amount(10)
            .call());
        assert!(pending
            .as_mut()
            .poll(&mut Context::from_waker(Waker::noop()))
            .is_pending());
    }
    assert_eq!((journal.started, journal.total), (1, 2));
    assert_eq!(polls.load(Ordering::SeqCst), 1);
    journal.total = 7;
    assert_eq!(journal.total, 7);
}

#[test]
fn async_shared_results_borrow_the_original_receiver() {
    let journal = Journal {
        started: 0,
        total: 0,
        text: String::from("journal"),
    };
    let result = ready(journal.text_builder().start(1).call());
    assert!(std::ptr::eq(result, &journal.text[1..]));
}

static DEFAULTS: AtomicUsize = AtomicUsize::new(0);
fn eager_default() -> usize {
    DEFAULTS.fetch_add(1, Ordering::SeqCst);
    5
}

struct Eager {
    calls: Arc<AtomicUsize>,
    polls: Arc<AtomicUsize>,
}

#[ergonomics::builder]
impl Eager {
    #[builder]
    fn future(
        &self,
        #[builder(default = eager_default())] value: usize,
    ) -> impl Future<Output = usize> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let polls = self.polls.clone();
        async move {
            polls.fetch_add(1, Ordering::SeqCst);
            value
        }
    }
}

#[test]
fn synchronous_methods_returning_futures_keep_eager_completion_semantics() {
    DEFAULTS.store(0, Ordering::SeqCst);
    let owner = Eager {
        calls: Arc::new(AtomicUsize::new(0)),
        polls: Arc::new(AtomicUsize::new(0)),
    };
    let builder = owner.future_builder();
    assert_eq!(DEFAULTS.load(Ordering::SeqCst), 0);
    let future = builder.call();
    assert_eq!(DEFAULTS.load(Ordering::SeqCst), 1);
    assert_eq!(owner.calls.load(Ordering::SeqCst), 1);
    assert_eq!(owner.polls.load(Ordering::SeqCst), 0);
    assert_eq!(ready(future), 5);
    assert_eq!(owner.polls.load(Ordering::SeqCst), 1);
}
