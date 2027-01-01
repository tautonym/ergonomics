use ergonomics_reference::batch_dispatch::BatchQueue;
use std::future::Future;
use std::task::{Context, Poll, Waker};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut queue = BatchQueue::new();
    let messages = queue
        .append_builder::<u8>()
        .encode(|value| format!("event-{value}"))
        .items([1, 2])
        .call()?;
    assert_eq!(messages, ["event-1", "event-2"]);

    let follow_up = queue
        .append_after_builder::<u8>()
        .ready(std::future::ready(()))
        .items([3])
        .encode(|value| format!("event-{value}"))
        .call();
    assert_eq!(ready(follow_up)?, ["event-3"]);
    assert_eq!(queue.len(), 3);
    println!(
        "{} messages committed through named iterator/callback inputs",
        queue.len()
    );
    Ok(())
}

fn ready<F: Future>(future: F) -> F::Output {
    let mut future = std::pin::pin!(future);
    match future
        .as_mut()
        .poll(&mut Context::from_waker(Waker::noop()))
    {
        Poll::Ready(output) => output,
        Poll::Pending => panic!("the supplied prerequisite must be immediately ready"),
    }
}
