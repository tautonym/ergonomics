use super::async_support::{Probe, Wait};
use std::cell::Cell;
use std::rc::Rc;
use std::task::Poll;

struct Backend {
    calls: Rc<Cell<usize>>,
    waits_dropped: Rc<Cell<usize>>,
}

impl Backend {
    async fn value(&self) -> u8 {
        self.calls.set(self.calls.get() + 1);
        Wait {
            polled: false,
            drops: self.waits_dropped.clone(),
        }
        .await;
        31
    }

    async fn take(self, input: Owned) -> Owned {
        self.calls.set(self.calls.get() + 1);
        Wait {
            polled: false,
            drops: self.waits_dropped,
        }
        .await;
        input
    }

    async fn failure<'a>(&self, error: &'a str) -> Result<(), &'a str> {
        Err(error)
    }
}

struct Owned {
    bytes: Box<[u8]>,
    drops: Rc<Cell<usize>>,
}

impl Drop for Owned {
    fn drop(&mut self) {
        self.drops.set(self.drops.get() + 1);
    }
}

trait Operations {
    async fn value(&self) -> u8;
    async fn take(self, input: Owned) -> Owned;
    async fn failure<'a>(&self, error: &'a str) -> Result<(), &'a str>;
}

struct Handle(Backend);

#[ergonomics::delegate(to = 0)]
impl Operations for Handle {
    async fn value(&self) -> u8;
    async fn take(self, input: Owned) -> Owned;
    async fn failure<'a>(&self, error: &'a str) -> Result<(), &'a str>;
}

fn handle(calls: &Rc<Cell<usize>>, waits_dropped: &Rc<Cell<usize>>) -> Handle {
    Handle(Backend {
        calls: calls.clone(),
        waits_dropped: waits_dropped.clone(),
    })
}

#[test]
fn native_async_trait_method_is_lazy_and_polls_its_target_once() {
    let calls = Rc::new(Cell::new(0));
    let waits_dropped = Rc::new(Cell::new(0));
    let handle = handle(&calls, &waits_dropped);
    let future = handle.value();
    assert_eq!(calls.get(), 0);
    let probe = Probe::new();
    let mut future = std::pin::pin!(future);
    assert!(probe.poll(future.as_mut()).is_pending());
    assert_eq!((calls.get(), probe.wakes()), (1, 1));
    assert_eq!(probe.poll(future.as_mut()), Poll::Ready(31));
    assert_eq!((calls.get(), waits_dropped.get()), (1, 1));
}

#[test]
fn pending_native_async_trait_call_cancels_normally() {
    let calls = Rc::new(Cell::new(0));
    let waits_dropped = Rc::new(Cell::new(0));
    let handle = handle(&calls, &waits_dropped);
    {
        let mut future = std::pin::pin!(handle.value());
        assert!(Probe::new().poll(future.as_mut()).is_pending());
    }
    assert_eq!((calls.get(), waits_dropped.get()), (1, 1));
}

#[test]
fn unpolled_consuming_trait_future_drops_inputs_without_calling_the_target() {
    let calls = Rc::new(Cell::new(0));
    let waits_dropped = Rc::new(Cell::new(0));
    let input_drops = Rc::new(Cell::new(0));
    drop(handle(&calls, &waits_dropped).take(Owned {
        bytes: Box::from([4]),
        drops: input_drops.clone(),
    }));
    assert_eq!(
        (calls.get(), waits_dropped.get(), input_drops.get()),
        (0, 0, 1)
    );
}

#[test]
fn native_async_trait_result_keeps_owned_identity() {
    let calls = Rc::new(Cell::new(0));
    let waits_dropped = Rc::new(Cell::new(0));
    let input_drops = Rc::new(Cell::new(0));
    let input = Owned {
        bytes: Box::from([4, 5]),
        drops: input_drops.clone(),
    };
    let address = input.bytes.as_ptr();
    let probe = Probe::new();
    let mut future = std::pin::pin!(handle(&calls, &waits_dropped).take(input));
    assert!(probe.poll(future.as_mut()).is_pending());
    let Poll::Ready(result) = probe.poll(future.as_mut()) else {
        panic!("expected completion")
    };
    assert_eq!(result.bytes.as_ptr(), address);
    assert_eq!(input_drops.get(), 0);
    drop(result);
    assert_eq!(input_drops.get(), 1);
}

#[test]
fn native_async_trait_methods_preserve_borrowed_error_lifetimes() {
    let calls = Rc::new(Cell::new(0));
    let waits_dropped = Rc::new(Cell::new(0));
    let handle = handle(&calls, &waits_dropped);
    let reason = String::from("retry later");
    let mut future = std::pin::pin!(handle.failure(&reason));
    let Poll::Ready(Err(error)) = Probe::new().poll(future.as_mut()) else {
        panic!("expected the borrowed error")
    };
    assert_eq!(error.as_ptr(), reason.as_ptr());
}
