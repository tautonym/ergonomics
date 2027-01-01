use std::cell::Cell;
use std::future::{poll_fn, Future};
use std::task::{Context, Poll, Waker};

struct Client {
    mappings: Cell<u32>,
    requests: Cell<u32>,
}

#[ergonomics::delegate(to = self)]
impl Client {
    fn prepare(&self, value: u32) -> u32 {
        self.mappings.set(self.mappings.get() + 1);
        value + 10
    }

    async fn request(&self, value: u32) -> u32 {
        self.requests.set(self.requests.get() + 1);
        let mut pending = true;
        poll_fn(move |context| {
            if pending {
                pending = false;
                context.waker().wake_by_ref();
                Poll::Pending
            } else {
                Poll::Ready(value)
            }
        })
        .await
    }

    #[delegate(method = request, args(self.prepare(value)))]
    async fn send(&self, value: u32) -> u32;
}

#[test]
fn mapped_async_expressions_start_on_poll_and_are_not_repeated_on_pending() {
    let client = Client {
        mappings: Cell::new(0),
        requests: Cell::new(0),
    };
    let future = client.send(2);
    assert_eq!((client.mappings.get(), client.requests.get()), (0, 0));
    let mut future = std::pin::pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    assert_eq!(future.as_mut().poll(&mut context), Poll::Pending);
    assert_eq!((client.mappings.get(), client.requests.get()), (1, 1));
    assert_eq!(future.as_mut().poll(&mut context), Poll::Ready(12));
    assert_eq!((client.mappings.get(), client.requests.get()), (1, 1));
}

#[test]
fn cancelling_before_poll_evaluates_no_mapping_or_target() {
    let client = Client {
        mappings: Cell::new(0),
        requests: Cell::new(0),
    };
    drop(client.send(3));
    assert_eq!((client.mappings.get(), client.requests.get()), (0, 0));
}
