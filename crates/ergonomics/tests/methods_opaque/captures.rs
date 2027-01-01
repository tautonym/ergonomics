use std::cell::Cell;
use std::future::Future;
use std::rc::Rc;

use super::support::{finish, Probe, SuspendOnce};

struct Tracked(Rc<Cell<u8>>);

impl Drop for Tracked {
    fn drop(&mut self) {
        self.0.set(self.0.get() + 1);
    }
}

struct Work {
    value: Tracked,
    created: Rc<Cell<u8>>,
    entered: Rc<Cell<u8>>,
}

#[ergonomics::method]
fn staged(work: Work) -> impl Future<Output = Tracked> {
    work.created.set(work.created.get() + 1);
    async move {
        work.entered.set(work.entered.get() + 1);
        SuspendOnce::new().await;
        work.value
    }
}

struct Observation {
    drops: Rc<Cell<u8>>,
    created: Rc<Cell<u8>>,
    entered: Rc<Cell<u8>>,
}

fn work() -> (Work, Observation) {
    let drops = Rc::new(Cell::new(0));
    let created = Rc::new(Cell::new(0));
    let entered = Rc::new(Cell::new(0));
    let work = Work {
        value: Tracked(Rc::clone(&drops)),
        created: Rc::clone(&created),
        entered: Rc::clone(&entered),
    };
    (
        work,
        Observation {
            drops,
            created,
            entered,
        },
    )
}

#[test]
fn unpolled_drop_runs_sync_construction_once_and_drops_the_owned_capture() {
    let (work, observed) = work();
    let future = work.staged();
    assert_eq!(observed.created.get(), 1);
    assert_eq!(observed.entered.get(), 0);
    drop(future);
    assert_eq!(observed.drops.get(), 1);
    assert_eq!(observed.entered.get(), 0);
}

#[test]
fn cancelling_the_opaque_future_after_pending_drops_the_capture_once() {
    let (work, observed) = work();
    {
        let mut future = std::pin::pin!(staged(work));
        let probe = Probe::new();
        assert!(probe.poll(future.as_mut()).is_pending());
        assert_eq!(probe.wakes(), 1);
        assert_eq!(observed.created.get(), 1);
        assert_eq!(observed.entered.get(), 1);
        assert_eq!(observed.drops.get(), 0);
    }
    assert_eq!(observed.drops.get(), 1);
}

#[test]
fn completing_the_opaque_future_moves_the_exact_capture_to_the_caller() {
    let (work, observed) = work();
    let output = finish(work.staged());
    assert_eq!(observed.created.get(), 1);
    assert_eq!(observed.entered.get(), 1);
    assert_eq!(observed.drops.get(), 0);
    assert!(Rc::ptr_eq(&output.0, &observed.drops));
    drop(output);
    assert_eq!(observed.drops.get(), 1);
}
