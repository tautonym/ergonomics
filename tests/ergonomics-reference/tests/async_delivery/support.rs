use super::*;

#[derive(Default)]
pub(super) struct WakeCount(AtomicUsize);

impl WakeCount {
    pub(super) fn recorded() -> (Arc<Self>, Waker) {
        let recorder = Arc::new(Self::default());
        let waker = Waker::from(Arc::clone(&recorder));
        (recorder, waker)
    }

    pub(super) fn count(&self) -> usize {
        self.0.load(Ordering::Relaxed)
    }
}

impl Wake for WakeCount {
    fn wake(self: Arc<Self>) {
        self.0.fetch_add(1, Ordering::Relaxed);
    }
}

pub(super) fn event(id: u64) -> Event {
    Event::new(id, b"order created".as_slice())
}

pub(super) fn rejection() -> TransportError {
    TransportError {
        code: 429,
        reason: String::from("partition is busy"),
    }
}

pub(super) fn poll<F: Future>(future: Pin<&mut F>, waker: &Waker) -> Poll<F::Output> {
    future.poll(&mut Context::from_waker(waker))
}

pub(super) fn accept<F: Future>(future: F, controller: &Controller) -> F::Output {
    let (recorder, waker) = WakeCount::recorded();
    let mut future = std::pin::pin!(future);
    assert!(poll(future.as_mut(), &waker).is_pending());
    assert_eq!(recorder.count(), 0);
    assert!(controller.accept_next());
    assert_eq!(recorder.count(), 1);
    let Poll::Ready(output) = poll(future.as_mut(), &waker) else {
        panic!("an accepted request must complete on its next poll");
    };
    output
}

pub(super) fn reject<F: Future>(
    future: F,
    controller: &Controller,
    error: TransportError,
) -> F::Output {
    let (recorder, waker) = WakeCount::recorded();
    let mut future = std::pin::pin!(future);
    assert!(poll(future.as_mut(), &waker).is_pending());
    controller.reject_next(error).unwrap();
    assert_eq!(recorder.count(), 1);
    let Poll::Ready(output) = poll(future.as_mut(), &waker) else {
        panic!("a rejected request must complete on its next poll");
    };
    output
}
