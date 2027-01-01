use super::*;

#[test]
fn a_combined_patch_accepts_a_new_batch_and_its_matching_capacity() {
    let topic = topic();
    let policy = policy(&topic);
    let label = policy.label().as_ref().unwrap().as_ptr();
    let updated = ConsumerPolicyPatch::new()
        .max_records(8)
        .max_buffered_records(16)
        .try_apply(policy)
        .unwrap();
    assert_eq!(updated.max_records(), 8);
    assert_eq!(updated.max_buffered_records(), 16);
    assert_eq!(updated.max_bytes(), 32);
    assert_eq!(updated.max_attempts(), 3);
    assert_eq!(updated.label().as_ref().unwrap().as_ptr(), label);
    assert!(std::ptr::eq(updated.topic(), &topic));
}

#[test]
fn optional_metadata_distinguishes_omission_setting_and_clearing() {
    let topic = topic();
    let unchanged = ConsumerPolicyPatch::new()
        .try_apply(policy(&topic))
        .unwrap();
    assert_eq!(unchanged.label().as_deref(), Some("primary"));
    let changed = ConsumerPolicyPatch::new()
        .label("secondary")
        .try_apply(unchanged)
        .unwrap();
    assert_eq!(changed.label().as_deref(), Some("secondary"));
    let cleared = ConsumerPolicyPatch::new()
        .maybe_label(None)
        .try_apply(changed)
        .unwrap();
    assert!(cleared.label().is_none());
    let restored = ConsumerPolicyPatch::new()
        .label("resumed")
        .try_apply(cleared)
        .unwrap();
    let cleared = ConsumerPolicyPatch::new()
        .clear_label()
        .try_apply(restored)
        .unwrap();
    assert!(cleared.label().is_none());
}

#[test]
fn a_default_patch_keeps_all_original_policy_values() {
    let topic = topic();
    let original = policy(&topic);
    let label = original.label().as_ref().unwrap().as_ptr();
    let patch = ConsumerPolicyPatch::default();
    assert!(patch.is_empty());
    let updated = patch.try_apply(original).unwrap();
    assert_eq!(updated.max_records(), 2);
    assert_eq!(updated.max_buffered_records(), 4);
    assert_eq!(updated.max_bytes(), 32);
    assert_eq!(updated.max_attempts(), 3);
    assert_eq!(updated.label().as_ref().unwrap().as_ptr(), label);
    assert!(std::ptr::eq(updated.topic(), &topic));
}
