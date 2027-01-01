use std::cell::{Cell, RefCell};
use std::future::Future;
use std::rc::Rc;

use super::support::{finish, Probe, SuspendOnce};

struct Event {
    value: String,
    drops: Rc<Cell<u8>>,
}

impl Drop for Event {
    fn drop(&mut self) {
        self.drops.set(self.drops.get() + 1);
    }
}

struct Failure(String);

trait Transport<U> {
    type Error;
    fn begin(&self, value: &U);
    fn complete(&self, value: U) -> Result<U, Self::Error>;
}

struct State {
    started: Cell<u8>,
    completed: Cell<u8>,
    failure: RefCell<Option<Failure>>,
}

struct LocalTransport(Rc<State>);

impl Transport<Event> for LocalTransport {
    type Error = (Event, Failure);

    fn begin(&self, _value: &Event) {
        self.0.started.set(self.0.started.get() + 1);
    }

    fn complete(&self, value: Event) -> Result<Event, Self::Error> {
        self.0.completed.set(self.0.completed.get() + 1);
        match self.0.failure.borrow_mut().take() {
            Some(error) => Err((value, error)),
            None => Ok(value),
        }
    }
}

struct Client<T>(T);

#[ergonomics::method]
async fn send<T, U>(client: &Client<T>, value: U) -> Result<U, T::Error>
where
    T: Transport<U>,
{
    client.0.begin(&value);
    SuspendOnce::new().await;
    client.0.complete(value)
}

fn client(failure: Option<Failure>) -> (Client<LocalTransport>, Rc<State>) {
    let state = Rc::new(State {
        started: Cell::new(0),
        completed: Cell::new(0),
        failure: RefCell::new(failure),
    });
    (Client(LocalTransport(Rc::clone(&state))), state)
}

fn event(drops: &Rc<Cell<u8>>) -> Event {
    Event {
        value: String::from("event"),
        drops: Rc::clone(drops),
    }
}

#[test]
fn async_owner_and_method_parameters_keep_exact_nonclone_values() {
    for method in [false, true] {
        let (client, state) = client(None);
        let drops = Rc::new(Cell::new(0));
        let event = event(&drops);
        let address = event.value.as_ptr();
        let result = if method {
            finish(client.send::<Event>(event))
        } else {
            finish(send(&client, event))
        };
        let Ok(value) = result else {
            panic!("successful transport")
        };
        assert_eq!(value.value.as_ptr(), address);
        assert_eq!((state.started.get(), state.completed.get()), (1, 1));
        assert_eq!(drops.get(), 0);
        drop(value);
        assert_eq!(drops.get(), 1);
    }
}

#[test]
fn associated_error_type_returns_the_original_event_and_cause() {
    for method in [false, true] {
        let failure = Failure(String::from("original failure"));
        let cause_address = failure.0.as_ptr();
        let (client, state) = client(Some(failure));
        let drops = Rc::new(Cell::new(0));
        let event = event(&drops);
        let event_address = event.value.as_ptr();
        let result = if method {
            finish(client.send(event))
        } else {
            finish(send(&client, event))
        };
        let Err((event, cause)) = result else {
            panic!("rejected transport")
        };
        assert_eq!(event.value.as_ptr(), event_address);
        assert_eq!(cause.0.as_ptr(), cause_address);
        assert_eq!((state.started.get(), state.completed.get()), (1, 1));
        assert_eq!(drops.get(), 0);
        drop(event);
        assert_eq!(drops.get(), 1);
    }
}

#[test]
fn unpolled_generic_method_releases_arguments_without_entering_the_transport() {
    let (client, state) = client(None);
    let drops = Rc::new(Cell::new(0));
    let future = client.send(event(&drops));
    assert_eq!((state.started.get(), drops.get()), (0, 0));
    drop(future);
    assert_eq!(
        (state.started.get(), state.completed.get(), drops.get()),
        (0, 0, 1)
    );
}

#[test]
fn pending_generic_method_cancellation_keeps_completed_effects_and_drops_captures() {
    let (client, state) = client(None);
    let drops = Rc::new(Cell::new(0));
    {
        let mut future = std::pin::pin!(client.send(event(&drops)));
        assert!(Probe::new().poll(future.as_mut()).is_pending());
        assert_eq!(
            (state.started.get(), state.completed.get(), drops.get()),
            (1, 0, 0)
        );
    }
    assert_eq!(
        (state.started.get(), state.completed.get(), drops.get()),
        (1, 0, 1)
    );
}

struct Slot<T>(T);

#[ergonomics::method]
async fn replace<T>(slot: &mut Slot<T>, value: T) -> T {
    SuspendOnce::new().await;
    std::mem::replace(&mut slot.0, value)
}

#[ergonomics::method]
async fn consume<T>(slot: Slot<T>) -> T {
    SuspendOnce::new().await;
    slot.0
}

#[test]
fn mutable_generic_async_method_returns_the_displaced_owned_value() {
    let mut slot = Slot(String::from("old"));
    let address = slot.0.as_ptr();
    let old = finish(slot.replace(String::from("new")));
    assert_eq!(old.as_ptr(), address);
    assert_eq!(slot.0, "new");
    assert_eq!(finish(replace(&mut slot, old)), "new");
    assert_eq!(slot.0.as_ptr(), address);
}

#[test]
fn cancelling_a_mutable_generic_future_releases_its_exclusive_borrow() {
    let mut slot = Slot(String::from("retained"));
    {
        let mut future = std::pin::pin!(slot.replace(String::from("pending")));
        assert!(Probe::new().poll(future.as_mut()).is_pending());
    }
    assert_eq!(slot.0, "retained");
    slot.0.push_str(" usable");
    assert_eq!(slot.0, "retained usable");
}

#[test]
fn consuming_generic_async_method_moves_a_local_non_send_value() {
    let drops = Rc::new(Cell::new(0));
    let event = event(&drops);
    let address = event.value.as_ptr();
    let output = finish(Slot(event).consume());
    assert_eq!(output.value.as_ptr(), address);
    assert_eq!(drops.get(), 0);
    drop(output);
    assert_eq!(drops.get(), 1);
}

fn require_send<F: Future + Send + 'static>(future: F) -> F {
    future
}

#[test]
fn naturally_send_generic_futures_keep_their_ordinary_capabilities() {
    assert_eq!(finish(require_send(Slot(7_u8).consume())), 7);
    assert_eq!(finish(require_send(consume(Slot(9_u8)))), 9);
}
