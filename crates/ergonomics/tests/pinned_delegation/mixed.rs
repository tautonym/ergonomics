use super::mixed_support::{Handle, Source, Stream};
use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};

type DynamicBody = dyn super::mixed_support::Body<Data = Box<[u8]>, Error = Box<[u8]>>;

#[derive(Default)]
struct Wakes(AtomicUsize);
impl Wake for Wakes {
    fn wake(self: Arc<Self>) {
        self.0.fetch_add(1, Ordering::Relaxed);
    }
}

#[test]
fn pinned_trait_poll_preserves_pending_wakes_data_and_error_identity() {
    let data = Box::<[u8]>::from([3, 4]);
    let error = Box::<[u8]>::from([9]);
    let data_address = data.as_ptr();
    let error_address = error.as_ptr();
    let mut handle = Handle {
        inner: Box::pin(Source::new([Ok(data), Err(error)])),
        projections: 0,
    };
    let wakes = Arc::new(Wakes::default());
    let waker = Waker::from(wakes.clone());
    let mut cx = Context::from_waker(&waker);
    assert_eq!(handle.default_label(), "stream");
    assert!(!handle.is_end_stream());
    assert_eq!(handle.local(), 0);
    assert!(Pin::new(&mut handle).poll_next(&mut cx).is_pending());
    assert_eq!(wakes.0.load(Ordering::Relaxed), 1);
    assert_eq!(handle.local(), 1);
    let Poll::Ready(Some(Ok(data))) = Pin::new(&mut handle).poll_next(&mut cx) else {
        panic!("expected data frame")
    };
    assert_eq!(data.as_ptr(), data_address);
    let Poll::Ready(Some(Err(error))) = Pin::new(&mut handle).poll_next(&mut cx) else {
        panic!("expected error frame")
    };
    assert_eq!(error.as_ptr(), error_address);
    assert!(handle.is_end_stream());
    assert!(matches!(
        Pin::new(&mut handle).poll_next(&mut cx),
        Poll::Ready(None)
    ));
    assert_eq!((handle.local(), handle.inner.calls()), (4, 4));
}

#[test]
fn selected_trait_poll_supports_an_unsized_target() {
    let inner: Pin<Box<DynamicBody>> = Box::pin(Source::new([]));
    let mut handle = Handle {
        inner,
        projections: 0,
    };
    let waker = Waker::from(Arc::new(Wakes::default()));
    let mut cx = Context::from_waker(&waker);
    assert!(Pin::new(&mut handle).poll_next(&mut cx).is_pending());
    assert!(matches!(
        Pin::new(&mut handle).poll_next(&mut cx),
        Poll::Ready(None)
    ));
    assert_eq!(handle.local(), 2);
}
