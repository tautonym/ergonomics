use crate::{available_after, ByteCount, ByteCountOverflow};

#[test]
fn constructors_and_conversions_keep_values_at_boundaries() {
    for value in [0, 1, u32::MAX as u64, u64::MAX] {
        assert_eq!(ByteCount::new(value), ByteCount::from(value));
        assert_eq!(u64::from(ByteCount::new(value)), value);
        assert_eq!(ByteCount::new(value).get(), value);
        assert_eq!(ByteCount::new(value).is_zero(), value == 0);
    }
    assert_eq!(ByteCount::from(u32::MAX).get(), u64::from(u32::MAX));
    assert_eq!(
        usize::try_from(ByteCount::try_from(64_usize).unwrap()),
        Ok(64_usize)
    );
    assert_eq!(
        usize::try_from(ByteCount::new(u64::MAX)),
        usize::try_from(u64::MAX).map_err(|_| ByteCountOverflow)
    );
}

#[test]
fn checked_arithmetic_and_error_traits_preserve_the_original_contract() {
    assert_eq!(
        ByteCount::new(u64::MAX).checked_add(ByteCount::new(1)),
        None
    );
    assert_eq!(ByteCount::new(0).checked_sub(ByteCount::new(1)), None);
    assert_eq!(
        ByteCount::new(19).checked_add(ByteCount::new(23)),
        Some(ByteCount::new(42))
    );
    assert_eq!(
        ByteCount::new(42).checked_sub(ByteCount::new(23)),
        Some(ByteCount::new(19))
    );
    assert!(std::error::Error::source(&ByteCountOverflow).is_none());
    assert_eq!(
        ByteCountOverflow.to_string(),
        "byte-count conversion would lose information"
    );
}

#[test]
fn the_shared_caller_handles_capacity_and_overflow_without_wrapping() {
    assert_eq!(
        available_after(ByteCount::new(128), ByteCount::new(16), 32),
        Ok(Some(ByteCount::new(72)))
    );
    assert_eq!(
        available_after(ByteCount::new(1), ByteCount::new(0), 1),
        Ok(None)
    );
    assert_eq!(
        available_after(ByteCount::new(u64::MAX), ByteCount::new(u64::MAX), 1),
        Ok(None)
    );
}
