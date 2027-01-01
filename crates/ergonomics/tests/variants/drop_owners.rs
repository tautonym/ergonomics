use super::Resource;
use ergonomics::Variants;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

static INSPECT_OWNER_DROPS: AtomicUsize = AtomicUsize::new(0);

#[derive(Variants)]
enum InspectDropOwner {
    #[variant(is, as_ref)]
    Data(Resource),
    #[variant(is, as_ref)]
    Closed,
}

impl Drop for InspectDropOwner {
    fn drop(&mut self) {
        INSPECT_OWNER_DROPS.fetch_add(1, Ordering::SeqCst);
    }
}

#[test]
fn drop_owners_support_predicates_and_borrowed_non_copy_payloads() {
    INSPECT_OWNER_DROPS.store(0, Ordering::SeqCst);
    let payload_drops = Arc::new(AtomicUsize::new(0));
    let event = InspectDropOwner::Data(Resource {
        value: Box::new(6),
        drops: Arc::clone(&payload_drops),
    });
    assert!(event.is_data());
    assert!(!event.is_closed());
    assert_eq!(*event.as_data().expect("data view").value, 6);
    assert!(event.as_closed().is_none());
    assert_eq!(INSPECT_OWNER_DROPS.load(Ordering::SeqCst), 0);
    assert_eq!(payload_drops.load(Ordering::SeqCst), 0);
    drop(event);
    assert_eq!(INSPECT_OWNER_DROPS.load(Ordering::SeqCst), 1);
    assert_eq!(payload_drops.load(Ordering::SeqCst), 1);
    let closed = InspectDropOwner::Closed;
    assert_eq!(closed.as_closed(), Some(()));
    drop(closed);
    assert_eq!(INSPECT_OWNER_DROPS.load(Ordering::SeqCst), 2);
}

static COPY_OWNER_DROPS: AtomicUsize = AtomicUsize::new(0);

#[derive(Variants)]
enum CopyDropOwner {
    #[variant(is, as_ref, try_into)]
    Code(u8),
    #[variant(is, as_ref, try_into)]
    Later(u8),
    #[variant(try_into)]
    Closed,
}

impl Drop for CopyDropOwner {
    fn drop(&mut self) {
        COPY_OWNER_DROPS.fetch_add(1, Ordering::SeqCst);
    }
}

#[test]
fn copy_and_unit_extraction_from_drop_owners_preserves_normal_destructors() {
    COPY_OWNER_DROPS.store(0, Ordering::SeqCst);
    let code = CopyDropOwner::Code(7);
    assert!(code.is_code());
    assert_eq!(code.as_code(), Some(&7));
    assert_eq!(code.try_into_code().ok(), Some(7));
    assert_eq!(COPY_OWNER_DROPS.load(Ordering::SeqCst), 1);

    let Err(later) = CopyDropOwner::Later(8).try_into_code() else {
        panic!("mismatch must preserve Drop owner");
    };
    assert_eq!(COPY_OWNER_DROPS.load(Ordering::SeqCst), 1);
    assert!(later.is_later());
    assert_eq!(later.as_later(), Some(&8));
    assert_eq!(later.try_into_later().ok(), Some(8));
    assert_eq!(COPY_OWNER_DROPS.load(Ordering::SeqCst), 2);

    assert!(CopyDropOwner::Closed.try_into_closed().is_ok());
    assert_eq!(COPY_OWNER_DROPS.load(Ordering::SeqCst), 3);
}
