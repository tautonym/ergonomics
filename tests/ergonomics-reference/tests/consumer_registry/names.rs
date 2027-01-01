use super::*;

#[test]
fn direct_owned_and_parsed_construction_share_canonical_identity() {
    let direct = ConsumerName::new(" \tBILLING.EU_1-2\r\n").unwrap();
    let owned = ConsumerName::try_from(String::from("BILLING.EU_1-2")).unwrap();
    let parsed: ConsumerName = "billing.eu_1-2".parse().unwrap();
    assert_eq!(direct, owned);
    assert_eq!(owned, parsed);
    assert_eq!(direct.as_ref(), "billing.eu_1-2");
    assert_eq!(direct.to_string(), "billing.eu_1-2");
}

#[test]
fn validation_applies_to_the_fully_normalized_byte_length() {
    let body = "A".repeat(MAX_CONSUMER_NAME_BYTES);
    let name = ConsumerName::new(format!(" \t{body}\r\n")).unwrap();
    assert_eq!(name.as_ref(), "a".repeat(MAX_CONSUMER_NAME_BYTES));

    let rejected = ConsumerName::new(format!("  {}!  ", "A".repeat(64))).unwrap_err();
    assert_eq!(rejected.error(), &NameError::TooLong { bytes: 65 });
    assert_eq!(rejected.value(), &format!("{}!", "a".repeat(64)));
}

#[test]
fn ascii_whitespace_only_inputs_fail_the_first_rule() {
    for input in ["", " ", "\t\n\x0c\r  "] {
        let rejected = ConsumerName::new(input).unwrap_err();
        assert_eq!(rejected.error(), &NameError::Empty);
        assert_eq!(rejected.value(), "");
    }
}

#[test]
fn unicode_whitespace_and_vertical_tab_are_explicitly_unsupported() {
    for input in ["\u{a0}BILLING\u{a0}", "\x0bBILLING\x0b", "\u{2003}"] {
        let rejected = ConsumerName::new(input).unwrap_err();
        assert_eq!(rejected.error(), &NameError::UnsupportedByte { index: 0 });
        assert_eq!(rejected.value(), &input.to_ascii_lowercase());
    }
}

#[test]
fn unsupported_byte_index_uses_the_normalized_candidate() {
    let rejected = ConsumerName::new(" \tBILL ING\r\n").unwrap_err();
    assert_eq!(rejected.error(), &NameError::UnsupportedByte { index: 4 });
    assert_eq!(rejected.value(), "bill ing");

    let rejected = ConsumerName::new("ABé").unwrap_err();
    assert_eq!(rejected.error(), &NameError::UnsupportedByte { index: 2 });
}

#[test]
fn accepted_owned_buffer_is_moved_through_the_pipeline() {
    let mut original = String::with_capacity(128);
    original.push_str("  BILLING  ");
    let pointer = original.as_ptr();
    let capacity = original.capacity();
    let name = ConsumerName::new(original).unwrap();
    assert_eq!(name.as_ref().as_ptr(), pointer);
    let recovered = name.into_inner();
    assert_eq!(recovered, "billing");
    assert_eq!(recovered.as_ptr(), pointer);
    assert_eq!(recovered.capacity(), capacity);
}

#[test]
fn rejected_owned_buffer_recovers_the_normalized_candidate() {
    let mut original = String::with_capacity(128);
    original.push_str("  BILLING!  ");
    let pointer = original.as_ptr();
    let capacity = original.capacity();
    let rejected = ConsumerName::new(original).unwrap_err();
    assert_eq!(rejected.value().as_ptr(), pointer);
    let (candidate, error) = rejected.into_parts();
    assert_eq!(candidate, "billing!");
    assert_eq!(candidate.as_ptr(), pointer);
    assert_eq!(candidate.capacity(), capacity);
    assert_eq!(error, NameError::UnsupportedByte { index: 7 });
}

#[test]
fn rejection_exposes_the_actual_cause_without_formatting_candidate_bytes() {
    use std::error::Error;

    let rejected = ConsumerName::new("SECRET!").unwrap_err();
    let cause = rejected
        .source()
        .unwrap()
        .downcast_ref::<NameError>()
        .unwrap();
    assert!(core::ptr::eq(cause, rejected.error()));
    assert_eq!(rejected.to_string(), rejected.error().to_string());
    assert!(!format!("{rejected:?}").contains("secret"));
    assert!(!rejected.to_string().contains("secret"));
}

#[test]
fn canonical_equality_order_and_hashes_agree() {
    use std::hash::{DefaultHasher, Hash, Hasher};

    let left = ConsumerName::new(" BILLING ").unwrap();
    let right = ConsumerName::new("billing").unwrap();
    assert_eq!(left.cmp(&right), core::cmp::Ordering::Equal);
    let mut left_hash = DefaultHasher::new();
    let mut right_hash = DefaultHasher::new();
    left.hash(&mut left_hash);
    right.hash(&mut right_hash);
    assert_eq!(left_hash.finish(), right_hash.finish());
}
