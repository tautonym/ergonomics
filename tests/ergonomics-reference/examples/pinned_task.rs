use std::future::{poll_fn, Future};
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

use ergonomics_reference::pinned_task::PinnedTask;

fn main() {
    let mut pending = true;
    let work = Box::pin(poll_fn(move |cx| {
        if pending {
            pending = false;
            cx.waker().wake_by_ref();
            Poll::Pending
        } else {
            Poll::Ready(Ok::<_, &'static str>("delivered"))
        }
    }));
    let mut task = PinnedTask::from_pinned("emails", work);
    let mut cx = Context::from_waker(Waker::noop());

    assert!(Pin::new(&mut task).poll(&mut cx).is_pending());
    println!("{}: pending", task.label());
    let Poll::Ready(result) = Pin::new(&mut task).poll(&mut cx) else {
        panic!("the second poll completes this example");
    };
    println!("{}: {}", task.label(), result.unwrap());
}
