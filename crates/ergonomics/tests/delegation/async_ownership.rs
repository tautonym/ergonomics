use super::async_support::{Probe, Wait};
use std::cell::Cell;
use std::rc::Rc;
use std::task::Poll;

struct Payload {
    bytes: Box<[u8]>,
    drops: Rc<Cell<usize>>,
}
impl Drop for Payload {
    fn drop(&mut self) {
        self.drops.set(self.drops.get() + 1);
    }
}
struct Backend {
    started: Rc<Cell<usize>>,
    waits_dropped: Rc<Cell<usize>>,
}
impl Backend {
    async fn take(self, payload: Payload) -> Payload {
        self.started.set(self.started.get() + 1);
        Wait {
            polled: false,
            drops: self.waits_dropped,
        }
        .await;
        payload
    }
    async fn fail<'a>(&self, error: &'a str) -> Result<(), &'a str> {
        Wait {
            polled: false,
            drops: self.waits_dropped.clone(),
        }
        .await;
        Err(error)
    }
}
struct Handle {
    inner: Backend,
}
#[ergonomics::delegate(to = inner)]
impl Handle {
    async fn take(self, payload: Payload) -> Payload;
    async fn fail<'a>(&self, error: &'a str) -> Result<(), &'a str>;
}

#[test]
fn consuming_async_calls_keep_input_identity_and_drop_unpolled_captures() {
    let started = Rc::new(Cell::new(0));
    let waits_dropped = Rc::new(Cell::new(0));
    let drops = Rc::new(Cell::new(0));
    let create = || Handle {
        inner: Backend {
            started: started.clone(),
            waits_dropped: waits_dropped.clone(),
        },
    };
    drop(create().take(Payload {
        bytes: Box::from([1, 2]),
        drops: drops.clone(),
    }));
    assert_eq!((started.get(), drops.get(), waits_dropped.get()), (0, 1, 0));
    let payload = Payload {
        bytes: Box::from([3, 4]),
        drops: drops.clone(),
    };
    let address = payload.bytes.as_ptr();
    let probe = Probe::new();
    let mut future = std::pin::pin!(create().take(payload));
    assert!(probe.poll(future.as_mut()).is_pending());
    let Poll::Ready(payload) = probe.poll(future.as_mut()) else {
        panic!("must complete")
    };
    assert_eq!(payload.bytes.as_ptr(), address);
    assert_eq!((started.get(), drops.get(), waits_dropped.get()), (1, 1, 1));
    drop(payload);
    assert_eq!(drops.get(), 2);
}

#[test]
fn async_results_retain_the_original_borrowed_error() {
    let handle = Handle {
        inner: Backend {
            started: Rc::new(Cell::new(0)),
            waits_dropped: Rc::new(Cell::new(0)),
        },
    };
    let error = String::from("retry later");
    let probe = Probe::new();
    let mut future = std::pin::pin!(handle.fail(&error));
    assert!(probe.poll(future.as_mut()).is_pending());
    let Poll::Ready(Err(returned)) = probe.poll(future.as_mut()) else {
        panic!("must reject")
    };
    assert_eq!(returned.as_ptr(), error.as_ptr());
}
