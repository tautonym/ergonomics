use std::cell::Cell;
use std::rc::Rc;

use super::support::{finish, SuspendOnce};

#[ergonomics::extension(pub ProducedExt)]
impl Rc<Cell<u8>> {
    async fn produced(self) -> impl DoubleEndedIterator<Item = u8> + Send {
        self.set(self.get() + 1);
        SuspendOnce::new().await;
        [self.get()].into_iter()
    }
}

fn send<T: Send>(value: T) -> T {
    value
}

async fn generic<S: ProducedExt>(source: S) -> impl DoubleEndedIterator<Item = u8> + Send {
    source.produced().await
}

#[test]
fn a_generic_caller_can_use_send_on_the_async_payload_without_a_send_future() {
    let state = Rc::new(Cell::new(7));
    let future = generic(Rc::clone(&state));
    assert_eq!(state.get(), 7);
    let values = send(finish(future));
    assert_eq!(values.rev().collect::<Vec<_>>(), [8]);
    assert_eq!(state.get(), 8);
}

#[ergonomics::extension(SliceExt)]
impl<T> [T] {
    async fn borrowed<'call>(
        &'call self,
    ) -> Option<impl DoubleEndedIterator<Item = &'call T> + 'call>
    where
        T: 'call,
    {
        SuspendOnce::new().await;
        Some(self.iter())
    }
}

struct NoTraits(u8);

#[test]
fn nested_async_payloads_keep_authored_generic_outlives_bounds() {
    let source = [NoTraits(3), NoTraits(9)];
    let mut values = finish(source.as_slice().borrowed()).unwrap();
    let last = values.next_back().unwrap();
    assert_eq!(last.0, 9);
    assert!(std::ptr::eq(last, &source[1]));
    assert!(std::ptr::eq(values.next().unwrap(), &source[0]));
}

#[ergonomics::extension(SnapshotExt)]
impl u8 {
    async fn snapshot(&self) -> impl Iterator<Item = u8> + 'static {
        let value = *self;
        SuspendOnce::new().await;
        std::iter::once(value)
    }
}

#[test]
fn an_authored_static_payload_outlives_the_completed_receiver_borrow() {
    let values = {
        let owner = 13_u8;
        finish(owner.snapshot())
    };
    assert_eq!(values.sum::<u8>(), 13);
}

#[ergonomics::extension(FactoryExt)]
impl u16 {
    async fn repeated<const N: usize>(value: u8) -> impl DoubleEndedIterator<Item = u8>
    where
        Self: Sized,
    {
        SuspendOnce::new().await;
        [value; N].into_iter()
    }
}

#[test]
fn async_associated_functions_can_return_an_opaque_const_generic_payload() {
    assert_eq!(
        finish(u16::repeated::<3>(7)).rev().collect::<Vec<_>>(),
        [7; 3]
    );
}
