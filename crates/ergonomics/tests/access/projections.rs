use ergonomics::Access;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

struct Resource {
    id: u8,
    drops: Arc<AtomicUsize>,
}

impl Drop for Resource {
    fn drop(&mut self) {
        self.drops.fetch_add(1, Ordering::SeqCst);
    }
}

#[derive(Access)]
struct OwnedRecord {
    #[get]
    #[into]
    payload: Resource,
    other: Resource,
}

#[test]
fn consuming_a_projection_moves_the_field_and_drops_the_rest_once() {
    let payload_drops = Arc::new(AtomicUsize::new(0));
    let other_drops = Arc::new(AtomicUsize::new(0));
    let record = OwnedRecord {
        payload: Resource {
            id: 7,
            drops: Arc::clone(&payload_drops),
        },
        other: Resource {
            id: 9,
            drops: Arc::clone(&other_drops),
        },
    };
    assert_eq!(record.payload().id, 7);
    assert_eq!(record.other.id, 9);
    let projected = record.into_payload();
    assert_eq!(projected.id, 7);
    assert_eq!(payload_drops.load(Ordering::SeqCst), 0);
    assert_eq!(other_drops.load(Ordering::SeqCst), 1);
    drop(projected);
    assert_eq!(payload_drops.load(Ordering::SeqCst), 1);
    assert_eq!(other_drops.load(Ordering::SeqCst), 1);
}

static ZERO_SIZED_DROPS: AtomicUsize = AtomicUsize::new(0);

struct ZeroSizedDrop;

impl Drop for ZeroSizedDrop {
    fn drop(&mut self) {
        ZERO_SIZED_DROPS.fetch_add(1, Ordering::SeqCst);
    }
}

#[derive(Access)]
struct ZeroSizedOwner {
    #[into]
    payload: Vec<u8>,
    _guard: ZeroSizedDrop,
}

#[test]
fn projection_preserves_owned_storage_and_runs_zero_sized_destructors() {
    ZERO_SIZED_DROPS.store(0, Ordering::SeqCst);
    let record = ZeroSizedOwner {
        payload: vec![1, 2, 3],
        _guard: ZeroSizedDrop,
    };
    assert_eq!(std::mem::size_of::<ZeroSizedDrop>(), 0);
    let pointer = record.payload.as_ptr();
    let payload = record.into_payload();
    assert_eq!(payload.as_ptr(), pointer);
    assert_eq!(ZERO_SIZED_DROPS.load(Ordering::SeqCst), 1);
}

#[derive(Access)]
struct CopyDropOwner {
    #[get(copy)]
    #[into]
    id: u8,
    #[into]
    finished: (),
    drops: Arc<AtomicUsize>,
}

impl Drop for CopyDropOwner {
    fn drop(&mut self) {
        self.drops.fetch_add(1, Ordering::SeqCst);
    }
}

#[test]
fn copy_and_unit_projections_from_drop_owners_keep_normal_drop_behavior() {
    let drops = Arc::new(AtomicUsize::new(0));
    let record = CopyDropOwner {
        id: 7,
        finished: (),
        drops: Arc::clone(&drops),
    };
    assert_eq!(record.id(), 7);
    assert_eq!(drops.load(Ordering::SeqCst), 0);
    assert_eq!(record.into_id(), 7);
    assert_eq!(drops.load(Ordering::SeqCst), 1);

    CopyDropOwner {
        id: 8,
        finished: (),
        drops: Arc::clone(&drops),
    }
    .into_finished();
    assert_eq!(drops.load(Ordering::SeqCst), 2);
}
