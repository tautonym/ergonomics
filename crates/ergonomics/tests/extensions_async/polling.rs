use std::cell::Cell;
use std::task::Poll;

use super::support::{finish, Probe, SuspendOnce};

struct Meter(Cell<u8>);

#[ergonomics::extension(pub ObservationExt)]
impl Meter {
    fn observations(&self) -> u8 {
        self.0.get()
    }

    async fn observe(&self, value: u16) -> u16 {
        self.0.set(self.0.get() + 1);
        SuspendOnce::new().await;
        self.0.set(self.0.get() + 1);
        value * 2
    }

    async fn reset(&mut self) {
        SuspendOnce::new().await;
        self.0.set(0);
    }
}

#[test]
fn native_body_is_lazy_and_wakes_before_returning_its_exact_value() {
    let meter = Meter(Cell::new(0));
    let future = meter.observe(17);
    assert_eq!(meter.observations(), 0);
    let mut future = std::pin::pin!(future);
    let probe = Probe::new();
    assert_eq!(probe.poll(future.as_mut()), Poll::Pending);
    assert_eq!(meter.observations(), 1);
    assert_eq!(probe.wakes(), 1);
    assert_eq!(probe.poll(future.as_mut()), Poll::Ready(34));
    assert_eq!(meter.observations(), 2);
    assert_eq!(probe.wakes(), 1);
}

#[test]
fn arguments_are_evaluated_at_call_time_while_the_body_waits_for_polling() {
    let meter = Meter(Cell::new(0));
    let evaluated = Cell::new(false);
    let future = meter.observe({
        evaluated.set(true);
        23
    });
    assert!(evaluated.get());
    assert_eq!(meter.observations(), 0);
    assert_eq!(finish(future), 46);
    assert_eq!(meter.observations(), 2);
}

#[test]
fn qualified_trait_call_has_the_same_async_execution_contract() {
    let meter = Meter(Cell::new(0));
    assert_eq!(finish(ObservationExt::observe(&meter, 9)), 18);
    assert_eq!(ObservationExt::observations(&meter), 2);
}

#[test]
fn omitted_return_type_remains_a_unit_future_in_a_mixed_group() {
    let mut meter = Meter(Cell::new(4));
    finish(meter.reset());
    assert_eq!(meter.observations(), 0);
}
