use ergonomics_reference::lifecycle_handle::Lifecycle;
use std::future::Future;
use std::task::{Context, Poll, Waker};

fn main() -> Result<(), ergonomics_reference::lifecycle_handle::Stopped> {
    let mut lifecycle = Lifecycle::new("worker");
    let status = lifecycle.status();
    lifecycle.mark_ready()?;
    let mut stopped = std::pin::pin!(status.stopped());
    let mut context = Context::from_waker(Waker::noop());
    assert!(stopped.as_mut().poll(&mut context).is_pending());
    lifecycle.stop();
    assert_eq!(stopped.as_mut().poll(&mut context), Poll::Ready(()));
    println!(
        "{}: {:?}, {} waiting",
        lifecycle.name(),
        status.phase(),
        status.waiting()
    );
    Ok(())
}
