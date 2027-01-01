//! Inputs scenarios.

use super::*;

#[test]
fn topic_adapters_share_validation_and_preserve_exact_input() {
    let owned = String::from("Orders.created-2_v1");
    let allocation = owned.as_ptr();
    let checked = Topic::try_from(owned).unwrap();
    assert_eq!(checked.as_ref().as_ptr(), allocation);
    assert_eq!(checked, "Orders.created-2_v1".parse().unwrap());
    assert_eq!(checked.to_string(), "Orders.created-2_v1");
    let extracted = checked.into_inner();
    assert_eq!(extracted.as_ptr(), allocation);

    assert_eq!("".parse::<Topic>().unwrap_err(), TopicError::Empty);
    for invalid in [" orders", "orders ", "order/events", "café"] {
        assert_eq!(
            invalid.parse::<Topic>().unwrap_err(),
            TopicError::UnsupportedCharacters {
                value: invalid.to_owned(),
            }
        );
    }
    assert!(Topic::new("a".repeat(128)).is_ok());
    assert_eq!(
        Topic::new("a".repeat(129)).unwrap_err(),
        TopicError::TooLong { bytes: 129 }
    );
}

#[test]
fn delivery_builder_and_constructor_preserve_borrows_and_validate_attempts() {
    let bytes = Vec::from(b"payload");
    let first = delivery(7, &bytes);
    assert_eq!(first.attempt(), 1);
    assert_eq!(first.offset(), Offset::from(7));
    assert_eq!(first.payload().as_ptr(), bytes.as_ptr());

    let later = Delivery::builder()
        .offset(7_u64)
        .payload(&bytes)
        .attempt(2)
        .build()
        .unwrap();
    assert_eq!(later.attempt(), 2);
    assert_eq!(later.payload().as_ptr(), bytes.as_ptr());
    assert_eq!(
        Delivery::new(7_u64.into(), &bytes, 0).unwrap_err(),
        ConsumerError::ZeroAttempt
    );
    assert_eq!(
        Delivery::builder()
            .offset(7_u64)
            .payload(&bytes)
            .attempt(0)
            .build()
            .unwrap_err(),
        ConsumerError::ZeroAttempt
    );
}
