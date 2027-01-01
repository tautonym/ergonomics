use super::async_support::{Probe, Wait};
use std::cell::Cell;
use std::pin::Pin;
use std::rc::Rc;
use std::task::Poll;

struct Input {
    value: Box<u8>,
    drops: Rc<Cell<usize>>,
}
impl Drop for Input {
    fn drop(&mut self) {
        self.drops.set(self.drops.get() + 1);
    }
}
struct Inner {
    calls: Rc<Cell<usize>>,
    waits_dropped: Rc<Cell<usize>>,
}
impl Inner {
    async fn take(self: Pin<&mut Self>, input: Input) -> Input {
        self.calls.set(self.calls.get() + 1);
        Wait {
            polled: false,
            drops: self.waits_dropped.clone(),
        }
        .await;
        input
    }
}
struct Handle {
    inner: Inner,
    projects: Rc<Cell<usize>>,
}
impl Handle {
    fn project(self: Pin<&mut Self>) -> Pin<&mut Inner> {
        let handle = self.get_mut();
        handle.projects.set(handle.projects.get() + 1);
        Pin::new(&mut handle.inner)
    }
}
#[ergonomics::delegate(to = inner)]
impl Handle {
    #[delegate(project = Self::project)]
    async fn take(self: Pin<&mut Self>, input: Input) -> Input;
}
fn setup() -> (Handle, Input, Rc<Cell<usize>>) {
    let drops = Rc::new(Cell::new(0));
    let handle = Handle {
        inner: Inner {
            calls: Rc::new(Cell::new(0)),
            waits_dropped: Rc::new(Cell::new(0)),
        },
        projects: Rc::new(Cell::new(0)),
    };
    let input = Input {
        value: Box::new(9),
        drops: drops.clone(),
    };
    (handle, input, drops)
}

#[test]
fn unpolled_async_delegation_neither_projects_nor_calls_target() {
    let (mut handle, input, drops) = setup();
    let future = Pin::new(&mut handle).take(input);
    drop(future);
    assert_eq!(drops.get(), 1);
    assert_eq!((handle.projects.get(), handle.inner.calls.get()), (0, 0));
    assert_eq!(handle.inner.waits_dropped.get(), 0);
}

#[test]
fn async_pending_and_ready_project_once_and_preserve_owned_result() {
    let (mut handle, input, drops) = setup();
    let address = &*input.value as *const u8;
    let projects = handle.projects.clone();
    let calls = handle.inner.calls.clone();
    let waits = handle.inner.waits_dropped.clone();
    let probe = Probe::new();
    let mut future = Box::pin(Pin::new(&mut handle).take(input));
    assert_eq!((projects.get(), calls.get()), (0, 0));
    assert!(probe.poll(future.as_mut()).is_pending());
    assert_eq!((projects.get(), calls.get(), probe.wakes()), (1, 1, 1));
    let Poll::Ready(output) = probe.poll(future.as_mut()) else {
        panic!("expected completed target")
    };
    assert_eq!(&*output.value as *const u8, address);
    assert_eq!(
        (projects.get(), calls.get(), waits.get(), drops.get()),
        (1, 1, 1, 0)
    );
    drop(output);
    assert_eq!(drops.get(), 1);
}

#[test]
fn cancelling_pending_async_delegation_drops_input_and_target_future_once() {
    let (mut handle, input, drops) = setup();
    let probe = Probe::new();
    let mut future = Box::pin(Pin::new(&mut handle).take(input));
    assert!(probe.poll(future.as_mut()).is_pending());
    drop(future);
    assert_eq!((drops.get(), handle.inner.waits_dropped.get()), (1, 1));
    assert_eq!((handle.projects.get(), handle.inner.calls.get()), (1, 1));
    let mut borrowed_again = Pin::new(&mut handle);
    assert_eq!(borrowed_again.as_mut().get_mut().projects.get(), 1);
}
