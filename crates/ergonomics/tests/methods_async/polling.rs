use std::cell::Cell;
use std::future::Future;
use std::task::Poll;

use super::support::{finish, Probe, SuspendOnce};

struct Meter {
    started: Cell<u8>,
    completed: Cell<u8>,
}

impl Meter {
    fn new() -> Self {
        Self {
            started: Cell::new(0),
            completed: Cell::new(0),
        }
    }
}

#[ergonomics::method]
async fn observe(meter: &Meter, value: u8) -> u8 {
    meter.started.set(meter.started.get() + 1);
    SuspendOnce::new().await;
    meter.completed.set(meter.completed.get() + 1);
    value
}

fn observe_polls(future: impl Future<Output = u8>, meter: &Meter) {
    let probe = Probe::new();
    let mut future = std::pin::pin!(future);
    assert_eq!(meter.started.get(), 0);
    assert_eq!(meter.completed.get(), 0);
    assert_eq!(probe.wakes(), 0);
    assert_eq!(probe.poll(future.as_mut()), Poll::Pending);
    assert_eq!(meter.started.get(), 1);
    assert_eq!(meter.completed.get(), 0);
    assert_eq!(probe.wakes(), 1);
    assert_eq!(probe.poll(future.as_mut()), Poll::Ready(7));
    assert_eq!(meter.started.get(), 1);
    assert_eq!(meter.completed.get(), 1);
    assert_eq!(probe.wakes(), 1);
}

#[test]
fn direct_function_body_is_lazy_and_forwards_a_pending_wake() {
    let meter = Meter::new();
    observe_polls(observe(&meter, 7), &meter);
}

#[test]
fn generated_method_body_is_lazy_and_forwards_the_same_pending_wake() {
    let meter = Meter::new();
    observe_polls(meter.observe(7), &meter);
}

#[test]
fn argument_expressions_run_at_call_while_both_bodies_remain_deferred() {
    let meter = Meter::new();
    let arguments = Cell::new(0);
    let method = meter.observe({
        arguments.set(arguments.get() + 1);
        7
    });
    assert_eq!(arguments.get(), 1);
    assert_eq!(meter.started.get(), 0);
    drop(method);
    let direct = observe(&meter, {
        arguments.set(arguments.get() + 1);
        7
    });
    assert_eq!(arguments.get(), 2);
    assert_eq!(meter.started.get(), 0);
    drop(direct);
    assert_eq!(meter.completed.get(), 0);
}

struct Counter(u8);

#[ergonomics::method]
async fn advance(counter: &mut Counter, after: &Cell<u8>) -> u8 {
    counter.0 += 1;
    after.set(counter.0);
    SuspendOnce::new().await;
    counter.0 += 1;
    after.set(counter.0);
    counter.0
}

fn mutable_polls(future: impl Future<Output = u8>, observed: &Cell<u8>) {
    let probe = Probe::new();
    let mut future = std::pin::pin!(future);
    assert_eq!(observed.get(), 0);
    assert!(probe.poll(future.as_mut()).is_pending());
    assert_eq!(observed.get(), 11);
    assert_eq!(probe.poll(future.as_mut()), Poll::Ready(12));
    assert_eq!(observed.get(), 12);
}

#[test]
fn mutable_receiver_changes_follow_authored_poll_boundaries() {
    let observed = Cell::new(0);
    let mut counter = Counter(10);
    mutable_polls(counter.advance(&observed), &observed);
    assert_eq!(counter.0, 12);
}

#[test]
fn direct_mutable_call_has_the_same_poll_boundaries() {
    let observed = Cell::new(0);
    let mut counter = Counter(10);
    mutable_polls(advance(&mut counter, &observed), &observed);
    assert_eq!(counter.0, 12);
}

#[test]
fn dropping_pending_mutable_method_releases_borrow_without_rollback() {
    let observed = Cell::new(0);
    let mut counter = Counter(10);
    {
        let mut future = std::pin::pin!(counter.advance(&observed));
        assert!(Probe::new().poll(future.as_mut()).is_pending());
    }
    assert_eq!(counter.0, 11);
    assert_eq!(observed.get(), 11);
    counter.0 += 2;
    assert_eq!(counter.0, 13);
}

struct Checker;

#[ergonomics::method]
async fn checked<'error>(
    _checker: &Checker,
    value: u8,
    failure: &'error str,
) -> Result<u8, &'error str> {
    SuspendOnce::new().await;
    if value == 0 {
        Err(failure)
    } else {
        Ok(value)
    }
}

#[test]
fn concrete_result_and_borrowed_error_are_forwarded_exactly() {
    let checker = Checker;
    let failure = String::from("declined");
    assert_eq!(finish(checker.checked(7, &failure)), Ok(7));
    assert_eq!(finish(checked(&checker, 7, &failure)), Ok(7));
    let direct = finish(checked(&checker, 0, &failure)).unwrap_err();
    let method = finish(checker.checked(0, &failure)).unwrap_err();
    assert!(std::ptr::eq(direct, method));
    assert_eq!(method.as_ptr(), failure.as_ptr());
}
