use ergonomics_reference::validated_batch::{Batch, BatchError};
use std::error::Error;

#[test]
fn rejection_recovers_the_exact_empty_vector() {
    let values = Vec::<u16>::with_capacity(8);
    let pointer = values.as_ptr();
    let capacity = values.capacity();
    let rejected = Batch::new(values).unwrap_err();
    assert_eq!(rejected.error(), &BatchError::Empty);
    assert_eq!(rejected.value().as_ptr(), pointer);
    let (values, cause) = rejected.into_parts();
    assert!(values.is_empty());
    assert_eq!(values.as_ptr(), pointer);
    assert_eq!(values.capacity(), capacity);
    assert_eq!(cause, BatchError::Empty);
}

#[test]
fn validation_and_error_reporting_need_no_element_traits() {
    struct Opaque;

    let rejected = Batch::<Opaque>::new(Vec::new()).err().unwrap();
    assert_eq!(rejected.to_string(), "batch must not be empty");
    assert_eq!(rejected.error(), &BatchError::Empty);
    assert!(format!("{rejected:?}").contains("Empty"));
    let source = rejected.source().unwrap();
    assert!(core::ptr::eq(
        source.downcast_ref::<BatchError>().unwrap(),
        rejected.error()
    ));
    assert!(rejected.into_parts().0.is_empty());
}

#[test]
fn one_element_is_a_valid_batch() {
    let batch = Batch::new(vec![7]).unwrap();
    assert_eq!(batch.items(), &[7]);
    assert_eq!(batch.into_inner(), vec![7]);
}
