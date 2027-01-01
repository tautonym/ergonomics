use std::cell::Cell;
use std::rc::Rc;

use super::support::{finish, Probe, SuspendOnce};

struct Tracked(Rc<Cell<u8>>);

impl Drop for Tracked {
    fn drop(&mut self) {
        self.0.set(self.0.get() + 1);
    }
}

struct Owner {
    guard: Tracked,
    entered: Rc<Cell<u8>>,
    completed: Rc<Cell<u8>>,
}

struct Observation {
    owner_drops: Rc<Cell<u8>>,
    argument_drops: Rc<Cell<u8>>,
    entered: Rc<Cell<u8>>,
    completed: Rc<Cell<u8>>,
}

impl Observation {
    fn new() -> Self {
        Self {
            owner_drops: Rc::new(Cell::new(0)),
            argument_drops: Rc::new(Cell::new(0)),
            entered: Rc::new(Cell::new(0)),
            completed: Rc::new(Cell::new(0)),
        }
    }

    fn owner(&self) -> Owner {
        Owner {
            guard: Tracked(Rc::clone(&self.owner_drops)),
            entered: Rc::clone(&self.entered),
            completed: Rc::clone(&self.completed),
        }
    }

    fn argument(&self) -> Tracked {
        Tracked(Rc::clone(&self.argument_drops))
    }

    fn state(&self) -> (u8, u8, u8, u8) {
        (
            self.owner_drops.get(),
            self.argument_drops.get(),
            self.entered.get(),
            self.completed.get(),
        )
    }
}

#[ergonomics::extension(TransferExt)]
impl Owner {
    async fn transfer(self, argument: Tracked, accept: bool) -> Result<Tracked, Tracked> {
        self.entered.set(self.entered.get() + 1);
        SuspendOnce::new().await;
        self.completed.set(self.completed.get() + 1);
        drop(self.guard);
        if accept {
            Ok(argument)
        } else {
            Err(argument)
        }
    }
}

#[test]
fn dropping_an_unpolled_future_drops_captures_without_entering_the_body() {
    let observed = Observation::new();
    let future = observed.owner().transfer(observed.argument(), true);
    assert_eq!(observed.state(), (0, 0, 0, 0));
    drop(future);
    assert_eq!(observed.state(), (1, 1, 0, 0));
}

#[test]
fn cancellation_after_pending_drops_captures_once_without_completing() {
    let observed = Observation::new();
    {
        let mut future = std::pin::pin!(TransferExt::transfer(
            observed.owner(),
            observed.argument(),
            true,
        ));
        let probe = Probe::new();
        assert!(probe.poll(future.as_mut()).is_pending());
        assert_eq!(probe.wakes(), 1);
        assert_eq!(observed.state(), (0, 0, 1, 0));
    }
    assert_eq!(observed.state(), (1, 1, 1, 0));
}

#[test]
fn success_returns_the_original_nonclone_argument_after_dropping_the_owner() {
    let observed = Observation::new();
    let Ok(value) = finish(observed.owner().transfer(observed.argument(), true)) else {
        panic!("the operation should succeed");
    };
    assert_eq!(observed.state(), (1, 0, 1, 1));
    assert!(Rc::ptr_eq(&value.0, &observed.argument_drops));
    drop(value);
    assert_eq!(observed.state(), (1, 1, 1, 1));
}

#[test]
fn failure_returns_the_original_error_without_debug_or_clone_bounds() {
    let observed = Observation::new();
    let Err(error) = finish(observed.owner().transfer(observed.argument(), false)) else {
        panic!("the operation should fail");
    };
    assert_eq!(observed.state(), (1, 0, 1, 1));
    assert!(Rc::ptr_eq(&error.0, &observed.argument_drops));
    drop(error);
    assert_eq!(observed.state(), (1, 1, 1, 1));
}

#[ergonomics::extension(MutationExt)]
impl Vec<u8> {
    async fn append_twice(&mut self, value: u8) {
        self.push(value);
        SuspendOnce::new().await;
        self.push(value + 1);
    }

    async fn finish(mut self, mut value: u8) -> Self
    where
        Self: Sized,
    {
        value += 1;
        SuspendOnce::new().await;
        self.push(value);
        self
    }
}

#[test]
fn cancelling_mutation_releases_the_borrow_and_preserves_completed_effects() {
    let mut values = vec![1];
    {
        let mut future = std::pin::pin!(values.append_twice(4));
        assert!(Probe::new().poll(future.as_mut()).is_pending());
    }
    assert_eq!(values, [1, 4]);
    values.push(9);
    finish(values.append_twice(6));
    assert_eq!(values, [1, 4, 9, 6, 7]);
}

#[test]
fn mutable_owned_bindings_remain_in_the_async_implementation() {
    let mut values = Vec::with_capacity(4);
    values.push(2);
    let allocation = values.as_ptr();
    let values = finish(MutationExt::finish(values, 7));
    assert_eq!(values, [2, 8]);
    assert_eq!(values.as_ptr(), allocation);
}
