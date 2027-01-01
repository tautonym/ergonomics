use super::Resource;
use ergonomics::Variants;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

#[derive(Variants)]
enum ResourceEvent {
    #[variant(is, as_ref, try_into)]
    Data(Resource),
    #[variant(is, as_ref, try_into)]
    Retry { resource: Resource, attempt: u8 },
    #[variant(is, as_ref, try_into)]
    Pair(Resource, Resource),
    #[variant(is, as_ref, try_into)]
    Closed,
}

#[test]
fn successful_owned_extraction_moves_a_non_clone_payload_unchanged() {
    let drops = Arc::new(AtomicUsize::new(0));
    let payload = Resource {
        value: Box::new(7),
        drops: Arc::clone(&drops),
    };
    let allocation = payload.value.as_ref() as *const u8;
    let event = ResourceEvent::Data(payload);
    assert!(event.is_data());
    assert!(!event.is_retry());
    let borrowed = event.as_data().expect("data view");
    assert_eq!(borrowed.value.as_ref() as *const u8, allocation);
    assert_eq!(drops.load(Ordering::SeqCst), 0);

    let Ok(payload) = event.try_into_data() else {
        panic!("expected data payload");
    };
    assert_eq!(payload.value.as_ref() as *const u8, allocation);
    assert_eq!(*payload.value, 7);
    assert_eq!(drops.load(Ordering::SeqCst), 0);
    drop(payload);
    assert_eq!(drops.load(Ordering::SeqCst), 1);
}

#[test]
fn extraction_mismatches_retain_the_original_enum_for_the_next_attempt() {
    let drops = Arc::new(AtomicUsize::new(0));
    let resource = Resource {
        value: Box::new(9),
        drops: Arc::clone(&drops),
    };
    let allocation = resource.value.as_ref() as *const u8;
    let event = ResourceEvent::Retry {
        resource,
        attempt: 3,
    };

    let Err(event) = event.try_into_data() else {
        panic!("retry must be returned on mismatch");
    };
    assert_eq!(drops.load(Ordering::SeqCst), 0);
    assert!(event.is_retry());
    let (resource, attempt) = event.as_retry().expect("unchanged retry view");
    assert_eq!((*resource.value, *attempt), (9, 3));
    assert_eq!(resource.value.as_ref() as *const u8, allocation);

    let Err(event) = event.try_into_closed() else {
        panic!("second mismatch must retain the retry");
    };
    assert_eq!(drops.load(Ordering::SeqCst), 0);
    let Ok((resource, attempt)) = event.try_into_retry() else {
        panic!("final matching extraction");
    };
    assert_eq!(attempt, 3);
    assert_eq!(resource.value.as_ref() as *const u8, allocation);
    assert_eq!(drops.load(Ordering::SeqCst), 0);
    drop(resource);
    assert_eq!(drops.load(Ordering::SeqCst), 1);
}

#[test]
fn dropping_a_failed_extraction_drops_its_preserved_payload_once() {
    let drops = Arc::new(AtomicUsize::new(0));
    let event = ResourceEvent::Data(Resource {
        value: Box::new(4),
        drops: Arc::clone(&drops),
    });
    let result = event.try_into_retry();
    assert!(result.is_err());
    assert_eq!(drops.load(Ordering::SeqCst), 0);
    drop(result);
    assert_eq!(drops.load(Ordering::SeqCst), 1);
}

#[test]
fn extracting_multiple_owned_fields_retains_each_values_drop_behavior() {
    let first_drops = Arc::new(AtomicUsize::new(0));
    let second_drops = Arc::new(AtomicUsize::new(0));
    let event = ResourceEvent::Pair(
        Resource {
            value: Box::new(1),
            drops: Arc::clone(&first_drops),
        },
        Resource {
            value: Box::new(2),
            drops: Arc::clone(&second_drops),
        },
    );
    assert!(event.is_pair());
    let (first, second) = event.as_pair().expect("borrowed pair");
    assert_eq!((*first.value, *second.value), (1, 2));
    let Ok((first, second)) = event.try_into_pair() else {
        panic!("owned pair");
    };
    assert_eq!(first_drops.load(Ordering::SeqCst), 0);
    assert_eq!(second_drops.load(Ordering::SeqCst), 0);
    drop(first);
    assert_eq!(first_drops.load(Ordering::SeqCst), 1);
    assert_eq!(second_drops.load(Ordering::SeqCst), 0);
    drop(second);
    assert_eq!(second_drops.load(Ordering::SeqCst), 1);

    let closed = ResourceEvent::Closed;
    assert!(closed.is_closed());
    assert!(closed.as_data().is_none());
    assert_eq!(closed.as_closed(), Some(()));
    assert!(closed.try_into_closed().is_ok());
}
