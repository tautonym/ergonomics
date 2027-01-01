use super::{adapted, original, support};

const ORIGINAL: original::ByteCount = original::ByteCount::new(8);
const ADAPTED: adapted::ByteCount = adapted::ByteCount::new(8);
const ORIGINAL_RAW: u64 = ORIGINAL.get();
const ADAPTED_RAW: u64 = ADAPTED.get();
const ORIGINAL_ZERO: bool = original::ByteCount::ZERO.is_zero();
const ADAPTED_ZERO: bool = adapted::ByteCount::ZERO.is_zero();
const ORIGINAL_SUM: Option<original::ByteCount> = ORIGINAL.checked_add(original::ByteCount::new(3));
const ADAPTED_SUM: Option<adapted::ByteCount> = ADAPTED.checked_add(adapted::ByteCount::new(3));
const ORIGINAL_DIFFERENCE: Option<original::ByteCount> =
    ORIGINAL.checked_sub(original::ByteCount::new(3));
const ADAPTED_DIFFERENCE: Option<adapted::ByteCount> =
    ADAPTED.checked_sub(adapted::ByteCount::new(3));

#[test]
fn constants_and_all_five_inherent_operations_remain_const_usable() {
    assert_eq!((ORIGINAL_RAW, ADAPTED_RAW), (8, 8));
    assert_eq!((ORIGINAL_ZERO, ADAPTED_ZERO), (true, true));
    assert_eq!(ORIGINAL_SUM.map(original::ByteCount::get), Some(11));
    assert_eq!(ADAPTED_SUM.map(adapted::ByteCount::get), Some(11));
    assert_eq!(ORIGINAL_DIFFERENCE.map(original::ByteCount::get), Some(5));
    assert_eq!(ADAPTED_DIFFERENCE.map(adapted::ByteCount::get), Some(5));
    assert_eq!(original::ByteCount::MAX.get(), u64::MAX);
    assert_eq!(adapted::ByteCount::MAX.get(), u64::MAX);
}

#[test]
fn shared_boundary_corpus_matches_both_modules_and_checked_integer_arithmetic() {
    let before = support::arithmetic(
        original::ByteCount::new,
        original::ByteCount::get,
        original::ByteCount::checked_add,
        original::ByteCount::checked_sub,
    );
    let after = support::arithmetic(
        adapted::ByteCount::new,
        adapted::ByteCount::get,
        adapted::ByteCount::checked_add,
        adapted::ByteCount::checked_sub,
    );
    assert_eq!(before, after);
    assert_eq!(after.len(), 256);
    for observation in after {
        assert_eq!(
            observation.sum,
            observation.left.checked_add(observation.right)
        );
        assert_eq!(
            observation.difference,
            observation.left.checked_sub(observation.right)
        );
    }
}

#[test]
fn maximum_addition_and_zero_subtraction_preserve_explicit_failure() {
    let before = original::ByteCount::MAX;
    let after = adapted::ByteCount::MAX;
    assert_eq!(before.checked_add(original::ByteCount::new(1)), None);
    assert_eq!(after.checked_add(adapted::ByteCount::new(1)), None);
    assert_eq!(original::ByteCount::ZERO.checked_sub(before), None);
    assert_eq!(adapted::ByteCount::ZERO.checked_sub(after), None);
    assert_eq!(before.get(), after.get());
    assert_eq!(before.get(), u64::MAX);
}

#[test]
fn zero_identity_and_self_subtraction_keep_copy_values_available() {
    for raw in support::VALUES {
        let before = original::ByteCount::new(raw);
        let after = adapted::ByteCount::new(raw);
        assert_eq!(before.checked_add(original::ByteCount::ZERO), Some(before));
        assert_eq!(after.checked_add(adapted::ByteCount::ZERO), Some(after));
        assert_eq!(before.checked_sub(original::ByteCount::ZERO), Some(before));
        assert_eq!(after.checked_sub(adapted::ByteCount::ZERO), Some(after));
        assert_eq!(before.checked_sub(before), Some(original::ByteCount::ZERO));
        assert_eq!(after.checked_sub(after), Some(adapted::ByteCount::ZERO));
        assert_eq!(before.is_zero(), raw == 0);
        assert_eq!(after.is_zero(), raw == 0);
        assert_eq!(before.get(), after.get());
    }
}
