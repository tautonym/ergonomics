//! Values scenarios.

use super::*;

#[test]
fn all_key_entry_points_apply_the_same_exact_grammar() {
    let text = "Orders/42.item_v2-ready";
    let parsed: Key = text.parse().unwrap();
    let owned = Key::try_from(text.to_owned()).unwrap();
    assert_eq!(parsed, owned);
    assert_eq!(parsed.as_ref(), text);
    assert_eq!(owned.into_inner(), text);
    assert_eq!(Key::new(""), Err(KeyError::Empty));
    for value in [" ", " orders/42", "orders/42 ", "a:b", "a?b", "café"] {
        assert!(matches!(
            value.parse::<Key>(),
            Err(KeyError::InvalidByte { .. })
        ));
        assert!(matches!(
            Key::try_from(value.to_owned()),
            Err(KeyError::InvalidByte { .. })
        ));
    }
    assert!(Key::new("a".repeat(MAX_KEY_BYTES)).is_ok());
    assert_eq!(
        Key::new("a".repeat(MAX_KEY_BYTES + 1)),
        Err(KeyError::TooLong {
            length: MAX_KEY_BYTES + 1,
            maximum: MAX_KEY_BYTES,
        }),
    );
}

#[test]
fn logical_keys_keep_case_and_use_consistent_hash_identity() {
    let keys: HashSet<_> = [key("orders/42"), key("Orders/42"), key("orders/42")]
        .into_iter()
        .collect();
    assert_eq!(keys.len(), 2);
    assert!(keys.contains(&key("orders/42")));
    assert!(keys.contains(&key("Orders/42")));
}

#[test]
fn payload_validation_preserves_owned_buffers_on_success_and_failure() {
    let bytes = vec![4, 5, 6];
    let allocation = bytes.as_ptr();
    let payload = Payload::try_from(bytes).unwrap();
    assert_eq!(payload.as_ref().as_ptr(), allocation);
    let bytes = payload.into_inner();
    assert_eq!(bytes.as_ptr(), allocation);
    assert!(Payload::new(Vec::new()).unwrap().as_ref().is_empty());
    assert_eq!(
        Payload::new(vec![0; MAX_PAYLOAD_BYTES])
            .unwrap()
            .as_ref()
            .len(),
        MAX_PAYLOAD_BYTES
    );

    let bytes = vec![8; MAX_PAYLOAD_BYTES + 1];
    let allocation = bytes.as_ptr();
    let rejected = Payload::try_from(bytes).unwrap_err();
    assert_eq!(rejected.length(), MAX_PAYLOAD_BYTES + 1);
    assert_eq!(rejected.maximum(), MAX_PAYLOAD_BYTES);
    let bytes = rejected.into_bytes();
    assert_eq!(bytes.as_ptr(), allocation);
    assert_eq!(bytes.len(), MAX_PAYLOAD_BYTES + 1);
}
