use ergonomics_reference::batch_dispatch::BatchQueue;
use std::cell::Cell;
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

struct Gate<'a> {
    polls: &'a Cell<usize>,
    drops: &'a Cell<usize>,
}

impl Future for Gate<'_> {
    type Output = ();

    fn poll(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<()> {
        let count = self.polls.get();
        self.polls.set(count + 1);
        if count == 0 {
            context.waker().wake_by_ref();
            Poll::Pending
        } else {
            Poll::Ready(())
        }
    }
}

impl Drop for Gate<'_> {
    fn drop(&mut self) {
        self.drops.set(self.drops.get() + 1);
    }
}

#[test]
fn unpolled_and_cancelled_calls_do_not_encode_or_commit() {
    let polls = Cell::new(0);
    let drops = Cell::new(0);
    let encoded = Cell::new(0);
    let mut queue = BatchQueue::new();
    let gate = || Gate {
        polls: &polls,
        drops: &drops,
    };
    drop(
        queue
            .append_after_builder::<u8>()
            .ready(gate())
            .items([1])
            .encode(|value| {
                encoded.set(encoded.get() + 1);
                value.to_string()
            })
            .call(),
    );
    assert_eq!((polls.get(), drops.get(), encoded.get()), (0, 1, 0));
    assert!(queue.is_empty());
    {
        let mut future = std::pin::pin!(queue
            .append_after_builder::<u8>()
            .items([1])
            .ready(gate())
            .encode(|value| {
                encoded.set(encoded.get() + 1);
                value.to_string()
            })
            .call());
        assert!(future
            .as_mut()
            .poll(&mut Context::from_waker(Waker::noop()))
            .is_pending());
    }
    assert_eq!((polls.get(), drops.get(), encoded.get()), (1, 2, 0));
    assert!(queue.is_empty());
}

#[test]
fn gate_completion_encodes_and_commits_once() {
    let polls = Cell::new(0);
    let drops = Cell::new(0);
    let encoded = Cell::new(0);
    let mut queue = BatchQueue::new();
    {
        let gate = Gate {
            polls: &polls,
            drops: &drops,
        };
        let mut future = std::pin::pin!(queue
            .append_after_builder::<u8>()
            .encode(|value| {
                encoded.set(encoded.get() + 1);
                value.to_string()
            })
            .items([1, 2])
            .ready(gate)
            .call());
        let mut context = Context::from_waker(Waker::noop());
        assert!(future.as_mut().poll(&mut context).is_pending());
        assert_eq!(encoded.get(), 0);
        let Poll::Ready(result) = future.as_mut().poll(&mut context) else {
            panic!("second poll must finish")
        };
        assert_eq!(result.unwrap(), ["1", "2"]);
    }
    assert_eq!((polls.get(), drops.get(), encoded.get()), (2, 1, 2));
    assert_eq!(queue.messages(), ["1", "2"]);
}
