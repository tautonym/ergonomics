use std::future::Future;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::task::{Context, Poll, Waker};

struct CountedText {
    text: &'static str,
    conversions: Arc<AtomicUsize>,
}

impl From<CountedText> for String {
    fn from(value: CountedText) -> Self {
        value.conversions.fetch_add(1, Ordering::SeqCst);
        String::from(value.text)
    }
}

struct MoveOnly {
    drops: Arc<AtomicUsize>,
}

impl Drop for MoveOnly {
    fn drop(&mut self) {
        self.drops.fetch_add(1, Ordering::SeqCst);
    }
}

fn ready<F: Future>(future: F) -> F::Output {
    let mut context = Context::from_waker(Waker::noop());
    let mut future = std::pin::pin!(future);
    match future.as_mut().poll(&mut context) {
        Poll::Ready(output) => output,
        Poll::Pending => panic!("expected a future ready on its first poll"),
    }
}

#[path = "functions/calls_and_defaults.rs"]
mod calls_and_defaults;
#[path = "functions/futures.rs"]
mod futures;
#[path = "functions/generics.rs"]
mod generics;
#[path = "functions/ownership.rs"]
mod ownership;
#[path = "functions/surface_contracts.rs"]
mod surface_contracts;
