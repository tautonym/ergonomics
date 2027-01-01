use super::*;

#[test]
fn rejection_returns_the_original_policy_and_reusable_owned_metadata() {
    let topic = topic();
    let original = policy(&topic);
    let old_label = original.label().as_ref().unwrap().as_ptr();
    let replacement = String::from("revised");
    let new_label = replacement.as_ptr();
    let rejection = ConsumerPolicyPatch::new()
        .max_records(8)
        .label(replacement)
        .try_apply(original)
        .unwrap_err();
    assert_eq!(
        *rejection.error(),
        PolicyError::BufferTooSmall {
            batch: 8,
            buffered: 4
        }
    );
    assert_eq!(
        rejection.original().label().as_ref().unwrap().as_ptr(),
        old_label
    );
    assert!(!rejection.patch().is_empty());
    assert_eq!(
        rejection.to_string(),
        "buffer capacity 4 is smaller than batch limit 8"
    );
    let source = std::error::Error::source(&rejection).unwrap();
    assert!(std::ptr::eq(
        source.downcast_ref::<PolicyError>().unwrap(),
        rejection.error()
    ));

    let (original, patch, error) = rejection.into_parts();
    assert_eq!(
        error,
        PolicyError::BufferTooSmall {
            batch: 8,
            buffered: 4
        }
    );
    assert_eq!(original.max_records(), 2);
    assert_eq!(original.label().as_ref().unwrap().as_ptr(), old_label);
    assert!(std::ptr::eq(original.topic(), &topic));
    let accepted = patch.max_buffered_records(16).try_apply(original).unwrap();
    assert_eq!(accepted.max_records(), 8);
    assert_eq!(accepted.max_buffered_records(), 16);
    assert_eq!(accepted.label().as_ref().unwrap().as_ptr(), new_label);
}

#[test]
fn rejected_candidates_follow_the_same_error_precedence_as_construction() {
    let topic = topic();
    for (patch, expected) in [
        (
            ConsumerPolicyPatch::new().max_records(0).max_bytes(0),
            PolicyError::ZeroRecords,
        ),
        (
            ConsumerPolicyPatch::new().max_records(8).max_bytes(0),
            PolicyError::BufferTooSmall {
                batch: 8,
                buffered: 4,
            },
        ),
        (
            ConsumerPolicyPatch::new().max_bytes(0).max_attempts(0),
            PolicyError::ZeroBytes,
        ),
        (
            ConsumerPolicyPatch::new().max_attempts(0).label(" "),
            PolicyError::ZeroAttempts,
        ),
        (
            ConsumerPolicyPatch::new().label(" \t"),
            PolicyError::BlankLabel,
        ),
    ] {
        let rejection = patch.try_apply(policy(&topic)).unwrap_err();
        assert_eq!(*rejection.error(), expected);
        assert_eq!(rejection.original().max_records(), 2);
        assert_eq!(rejection.original().max_bytes(), 32);
        assert_eq!(rejection.original().max_attempts(), 3);
        assert_eq!(rejection.original().label().as_deref(), Some("primary"));
    }
}

#[test]
fn an_explicit_clear_can_correct_a_rejected_blank_label() {
    let topic = topic();
    let rejection = ConsumerPolicyPatch::new()
        .label(" ")
        .try_apply(policy(&topic))
        .unwrap_err();
    let (original, patch, error) = rejection.into_parts();
    assert_eq!(error, PolicyError::BlankLabel);
    let accepted = patch.clear_label().try_apply(original).unwrap();
    assert!(accepted.label().is_none());
    assert_eq!(accepted.max_records(), 2);
}
