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

#[ergonomics::method]
async fn transfer(owner: Owner, argument: Tracked) -> Tracked {
    owner.entered.set(owner.entered.get() + 1);
    SuspendOnce::new().await;
    owner.completed.set(owner.completed.get() + 1);
    drop(owner.guard);
    argument
}

fn cancel_unpolled(future: impl Future<Output = Tracked>, observed: &Observation) {
    assert_eq!(observed.state(), (0, 0, 0, 0));
    drop(future);
    assert_eq!(observed.state(), (1, 1, 0, 0));
}

fn cancel_pending(future: impl Future<Output = Tracked>, observed: &Observation) {
    {
        let mut future = std::pin::pin!(future);
        assert!(Probe::new().poll(future.as_mut()).is_pending());
        assert_eq!(observed.state(), (0, 0, 1, 0));
    }
    assert_eq!(observed.state(), (1, 1, 1, 0));
}

fn complete(future: impl Future<Output = Tracked>, observed: &Observation) {
    let value = finish(future);
    assert_eq!(observed.state(), (1, 0, 1, 1));
    assert!(Rc::ptr_eq(&value.0, &observed.argument_drops));
    drop(value);
    assert_eq!(observed.state(), (1, 1, 1, 1));
}

#[test]
fn unpolled_method_owns_and_drops_receiver_and_argument_without_running_body() {
    let observed = Observation::new();
    cancel_unpolled(observed.owner().transfer(observed.argument()), &observed);
}

#[test]
fn unpolled_direct_call_has_the_same_capture_lifetime() {
    let observed = Observation::new();
    cancel_unpolled(transfer(observed.owner(), observed.argument()), &observed);
}

#[test]
fn cancelling_pending_method_drops_each_capture_once_without_completing() {
    let observed = Observation::new();
    cancel_pending(observed.owner().transfer(observed.argument()), &observed);
}

#[test]
fn cancelling_pending_direct_call_has_the_same_capture_lifetime() {
    let observed = Observation::new();
    cancel_pending(transfer(observed.owner(), observed.argument()), &observed);
}

#[test]
fn consuming_method_moves_the_exact_nonclone_argument_to_its_output() {
    let observed = Observation::new();
    complete(observed.owner().transfer(observed.argument()), &observed);
}

#[test]
fn direct_function_moves_the_same_output_without_cloning() {
    let observed = Observation::new();
    complete(transfer(observed.owner(), observed.argument()), &observed);
}
