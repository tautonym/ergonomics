use super::MoveOnly;
use ergonomics::Access;
use std::ops::Deref;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

#[derive(Access)]
struct BorrowedRecord {
    #[get]
    value: MoveOnly,
    #[get]
    label: Option<String>,
    hidden: u8,
}

#[test]
fn borrowed_getters_return_the_original_field_with_its_exact_type() {
    let record = BorrowedRecord {
        value: MoveOnly(7),
        label: Some(String::from("audit")),
        hidden: 9,
    };
    let value: &MoveOnly = record.value();
    let label: &Option<String> = record.label();
    assert!(std::ptr::eq(value, &record.value));
    assert!(std::ptr::eq(label, &record.label));
    assert_eq!(value.0, 7);
    assert_eq!(label.as_deref(), Some("audit"));
    assert_eq!(record.hidden, 9);
}

#[derive(Access)]
struct CopiedRecord<'a> {
    #[get(copy)]
    attempts: u8,
    #[get(copy)]
    name: &'a str,
    #[get(copy)]
    priority: Option<u8>,
}

#[test]
fn copy_getters_keep_the_owner_and_the_fields_original_reference_lifetime() {
    let name = String::from("worker");
    let retained = {
        let record = CopiedRecord {
            attempts: 3,
            name: &name,
            priority: Some(2),
        };
        assert_eq!(record.attempts(), 3);
        assert_eq!(record.priority(), Some(2));
        assert_eq!(record.attempts, 3);
        record.name()
    };
    assert_eq!(retained, "worker");
    assert_eq!(retained.as_ptr(), name.as_ptr());
}

struct CountedClone {
    value: u8,
    clones: Arc<AtomicUsize>,
}

impl Clone for CountedClone {
    fn clone(&self) -> Self {
        self.clones.fetch_add(1, Ordering::SeqCst);
        Self {
            value: self.value,
            clones: Arc::clone(&self.clones),
        }
    }
}

#[derive(Access)]
struct ClonedRecord {
    #[get(clone)]
    value: CountedClone,
    #[get(clone, name = duplicate_label)]
    label: CountedClone,
}

#[test]
fn explicit_clone_getters_clone_once_and_allow_a_deliberate_name() {
    let clones = Arc::new(AtomicUsize::new(0));
    let record = ClonedRecord {
        value: CountedClone {
            value: 1,
            clones: Arc::clone(&clones),
        },
        label: CountedClone {
            value: 2,
            clones: Arc::clone(&clones),
        },
    };
    assert_eq!(clones.load(Ordering::SeqCst), 0);
    let cloned = record.clone_value();
    assert_eq!(clones.load(Ordering::SeqCst), 1);
    assert_eq!((cloned.value, record.value.value), (1, 1));
    assert_eq!(record.duplicate_label().value, 2);
    assert_eq!(clones.load(Ordering::SeqCst), 2);
}

#[derive(Access)]
struct SharedRecord<T> {
    #[get(clone)]
    value: Arc<T>,
    #[get]
    label: String,
}

#[test]
fn cloning_a_shared_field_does_not_require_its_payload_to_implement_clone() {
    let record = SharedRecord {
        value: Arc::new(MoveOnly(4)),
        label: String::from("shared"),
    };
    let cloned = record.clone_value();
    assert!(Arc::ptr_eq(&cloned, &record.value));
    assert_eq!(Arc::strong_count(&record.value), 2);
    assert_eq!(cloned.0, 4);
    assert_eq!(record.label(), "shared");
}

#[derive(Access)]
struct IndependentBounds<T> {
    #[get]
    borrowed: T,
    #[get(copy)]
    copied: T,
    #[get(clone)]
    cloned: T,
    #[get(deref)]
    viewed: T,
}

#[test]
fn method_trait_bounds_do_not_restrict_unrelated_access() {
    let record = IndependentBounds {
        borrowed: MoveOnly(1),
        copied: MoveOnly(2),
        cloned: MoveOnly(3),
        viewed: MoveOnly(4),
    };
    assert_eq!(record.borrowed().0, 1);
    assert_eq!(
        (record.copied.0, record.cloned.0, record.viewed.0),
        (2, 3, 4)
    );
}

#[derive(Access)]
struct Views {
    #[get(deref)]
    topic: String,
    #[get(deref)]
    payload: Vec<u8>,
}

#[test]
fn deref_getters_borrow_str_and_slice_views_without_allocating() {
    let record = Views {
        topic: String::from("audit.events"),
        payload: vec![1, 2, 3],
    };
    let topic: &str = record.topic();
    let payload: &[u8] = record.payload();
    assert_eq!(topic, "audit.events");
    assert_eq!(payload, [1, 2, 3]);
    assert_eq!(topic.as_ptr(), record.topic.as_ptr());
    assert_eq!(payload.as_ptr(), record.payload.as_ptr());
}

struct CountedDeref {
    value: String,
    dereferences: Arc<AtomicUsize>,
}

impl Deref for CountedDeref {
    type Target = str;

    fn deref(&self) -> &str {
        self.dereferences.fetch_add(1, Ordering::SeqCst);
        self.value.as_str()
    }
}

#[derive(Access)]
struct CustomView {
    #[get(deref)]
    value: CountedDeref,
}

#[test]
fn a_requested_deref_uses_the_fields_implementation_once() {
    let dereferences = Arc::new(AtomicUsize::new(0));
    let record = CustomView {
        value: CountedDeref {
            value: String::from("custom"),
            dereferences: Arc::clone(&dereferences),
        },
    };
    let view: &str = record.value();
    assert_eq!(dereferences.load(Ordering::SeqCst), 1);
    assert_eq!(view, "custom");
    assert_eq!(view.as_ptr(), record.value.value.as_ptr());
}
