use std::cell::{Cell, RefCell};
use std::future::Future;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

thread_local! {
    static ASYNC_EVENTS: RefCell<Vec<&'static str>> = const { RefCell::new(Vec::new()) };
}

struct Tracked {
    bytes: Vec<u8>,
    drops: Rc<Cell<usize>>,
}

impl Drop for Tracked {
    fn drop(&mut self) {
        self.drops.set(self.drops.get() + 1);
    }
}

fn async_default() -> u8 {
    ASYNC_EVENTS.with(|events| events.borrow_mut().push("default"));
    3
}

#[ergonomics::builder]
async fn borrowed_result<'a, T>(
    value: T,
    bytes: &'a [u8],
    #[builder(default = async_default())] attempt: u8,
) -> (T, &'a [u8], u8) {
    ASYNC_EVENTS.with(|events| events.borrow_mut().push("body"));
    (value, bytes, attempt)
}

fn ready<F: Future>(future: F) -> F::Output {
    let mut context = Context::from_waker(Waker::noop());
    let mut future = std::pin::pin!(future);
    match future.as_mut().poll(&mut context) {
        Poll::Ready(value) => value,
        Poll::Pending => panic!("this reference future completes on its first poll"),
    }
}

#[test]
fn async_required_values_keep_lazy_defaults_local_borrows_and_unpolled_cleanup() {
    ASYNC_EVENTS.with(|events| events.borrow_mut().clear());
    let bytes = vec![5, 6];
    let drops = Rc::new(Cell::new(0));
    let unpolled = borrowed_result_builder()
        .value(Tracked {
            bytes: vec![1],
            drops: Rc::clone(&drops),
        })
        .bytes(&bytes)
        .call();
    ASYNC_EVENTS.with(|events| assert!(events.borrow().is_empty()));
    drop(unpolled);
    assert_eq!(drops.get(), 1);
    ASYNC_EVENTS.with(|events| assert!(events.borrow().is_empty()));

    let owned = vec![2, 3, 4];
    let allocation = owned.as_ptr();
    let future = borrowed_result_builder()
        .bytes(&bytes)
        .value(Tracked {
            bytes: owned,
            drops: Rc::clone(&drops),
        })
        .call();
    ASYNC_EVENTS.with(|events| assert!(events.borrow().is_empty()));
    let (retained, borrowed, attempt) = ready(future);
    assert_eq!(retained.bytes.as_ptr(), allocation);
    assert!(std::ptr::eq(borrowed, bytes.as_slice()));
    assert_eq!(attempt, 3);
    ASYNC_EVENTS.with(|events| assert_eq!(*events.borrow(), ["default", "body"]));
    assert_eq!(drops.get(), 1);
    drop(retained);
    assert_eq!(drops.get(), 2);
}
