use std::cell::{Cell, RefCell};
use std::future::Future;
use std::marker::PhantomPinned;
use std::pin::Pin;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};

#[derive(Default)]
pub struct Trace {
    pub polls: Cell<usize>,
    pub drops: Cell<usize>,
    pub addresses: RefCell<Vec<usize>>,
    pub events: RefCell<Vec<&'static str>>,
}

pub struct Pulse<T> {
    output: RefCell<Option<T>>,
    trace: Rc<Trace>,
    _pin: PhantomPinned,
}

impl<T> Pulse<T> {
    pub fn new(output: T, trace: Rc<Trace>) -> Self {
        Self {
            output: RefCell::new(Some(output)),
            trace,
            _pin: PhantomPinned,
        }
    }
}

impl<T> Future for Pulse<T> {
    type Output = T;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<T> {
        let this = self.as_ref().get_ref();
        this.trace
            .addresses
            .borrow_mut()
            .push(this as *const _ as usize);
        let count = this.trace.polls.get();
        this.trace.polls.set(count + 1);
        if count == 0 {
            this.trace.events.borrow_mut().push("pending");
            cx.waker().wake_by_ref();
            Poll::Pending
        } else {
            this.trace.events.borrow_mut().push("ready");
            Poll::Ready(this.output.borrow_mut().take().expect("polled after ready"))
        }
    }
}

impl<T> Drop for Pulse<T> {
    fn drop(&mut self) {
        self.trace
            .addresses
            .borrow_mut()
            .push(self as *const _ as usize);
        self.trace.drops.set(self.trace.drops.get() + 1);
        self.trace.events.borrow_mut().push("drop");
    }
}

pub struct ManualTask<'a, F: Future + ?Sized> {
    pub label: &'a str,
    inner: Pin<Box<F>>,
}

impl<'a, F: Future + ?Sized> ManualTask<'a, F> {
    pub fn new(label: &'a str, inner: Pin<Box<F>>) -> Self {
        Self { label, inner }
    }
}

impl<F: Future + ?Sized> Future for ManualTask<'_, F> {
    type Output = F::Output;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        self.get_mut().inner.as_mut().poll(cx)
    }
}

#[derive(Default)]
pub struct WakeCount(AtomicUsize);

impl Wake for WakeCount {
    fn wake(self: Arc<Self>) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }

    fn wake_by_ref(self: &Arc<Self>) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

pub fn complete<F: Future + Unpin>(mut task: F, trace: &Trace) -> F::Output {
    let wakes = Arc::new(WakeCount::default());
    let waker = Waker::from(Arc::clone(&wakes));
    let mut cx = Context::from_waker(&waker);
    assert!(Pin::new(&mut task).poll(&mut cx).is_pending());
    assert_eq!(wakes.0.load(Ordering::SeqCst), 1);
    assert_eq!(trace.polls.get(), 1);
    assert_eq!(trace.drops.get(), 0);

    // Move the wrapper after polling; the pinned future remains at its address.
    let mut moved = Box::new(task);
    let Poll::Ready(output) = Pin::new(moved.as_mut()).poll(&mut cx) else {
        panic!("second poll must complete");
    };
    assert_eq!(wakes.0.load(Ordering::SeqCst), 1);
    assert_eq!(trace.polls.get(), 2);
    drop(moved);
    assert_trace(trace, &["pending", "ready", "drop"]);
    output
}

pub fn cancel<F: Future + Unpin>(mut task: F, trace: &Trace, poll: bool) {
    let wakes = Arc::new(WakeCount::default());
    let waker = Waker::from(Arc::clone(&wakes));
    if poll {
        assert!(Pin::new(&mut task)
            .poll(&mut Context::from_waker(&waker))
            .is_pending());
    }
    drop(task);
    assert_eq!(trace.polls.get(), usize::from(poll));
    assert_eq!(wakes.0.load(Ordering::SeqCst), usize::from(poll));
    assert_trace(
        trace,
        if poll {
            &["pending", "drop"]
        } else {
            &["drop"]
        },
    );
}

fn assert_trace(trace: &Trace, events: &[&str]) {
    assert_eq!(&*trace.events.borrow(), events);
    assert_eq!(trace.drops.get(), 1);
    let addresses = trace.addresses.borrow();
    assert!(addresses.iter().all(|address| *address == addresses[0]));
}

pub struct Payload(pub Rc<Cell<usize>>);

impl Drop for Payload {
    fn drop(&mut self) {
        self.0.set(self.0.get() + 1);
    }
}
