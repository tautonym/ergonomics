use ergonomics_reference::command_plan::{prepare_after_builder, PlanError};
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
fn cancellation_before_readiness_drops_inputs_without_encoding() {
    let polls = Cell::new(0);
    let drops = Cell::new(0);
    let encoded = Cell::new(0);
    {
        let future = prepare_after_builder::<u16>()
            .ready(Gate {
                polls: &polls,
                drops: &drops,
            })
            .scope("events")
            .commands([1, 2])
            .encode(|id| {
                encoded.set(encoded.get() + 1);
                id.to_string()
            })
            .call();
        assert_eq!(polls.get(), 0);
        let mut future = std::pin::pin!(future);
        assert!(future
            .as_mut()
            .poll(&mut Context::from_waker(Waker::noop()))
            .is_pending());
        assert_eq!(polls.get(), 1);
        assert_eq!(encoded.get(), 0);
    }
    assert_eq!(drops.get(), 1);
    assert_eq!(encoded.get(), 0);
}

#[test]
fn readiness_then_validation_returns_the_plan_or_authored_error() {
    let scope = String::from("events");
    let polls = Cell::new(0);
    let drops = Cell::new(0);
    let mut future = std::pin::pin!(prepare_after_builder::<u16>()
        .scope(scope.as_str())
        .commands([3])
        .encode(|id| format!("publish-{id}"))
        .ready(Gate {
            polls: &polls,
            drops: &drops
        })
        .call());
    let mut context = Context::from_waker(Waker::noop());
    assert!(future.as_mut().poll(&mut context).is_pending());
    let Poll::Ready(Ok(plan)) = future.as_mut().poll(&mut context) else {
        panic!("second poll must return a plan")
    };
    assert_eq!(polls.get(), 2);
    assert_eq!(drops.get(), 1);
    assert_eq!(plan.commands(), ["publish-3"]);
    assert!(std::ptr::eq(plan.scope(), scope.as_str()));

    let mut invalid = std::pin::pin!(prepare_after_builder::<u16>()
        .scope("events")
        .commands([3])
        .encode(|id| id.to_string())
        .ready(std::future::ready(()))
        .limit(0)
        .call());
    assert_eq!(
        invalid.as_mut().poll(&mut context),
        Poll::Ready(Err(PlanError::ZeroLimit))
    );
}
