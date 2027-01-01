use super::{adapted, original, support};

#[test]
fn u64_construction_and_consuming_conversion_preserve_every_boundary_sample() {
    for raw in support::VALUES {
        let before = original::ByteCount::from(raw);
        let after = adapted::ByteCount::from(raw);
        assert_eq!(before, original::ByteCount::new(raw));
        assert_eq!(after, adapted::ByteCount::new(raw));
        assert_eq!(before.get(), after.get());
        assert_eq!(u64::from(before), raw);
        assert_eq!(u64::from(after), raw);
    }
}

#[test]
fn u32_widening_stays_lossless_and_independent_of_the_generated_u64_route() {
    for raw in [0_u32, 1, u16::MAX.into(), u32::MAX - 1, u32::MAX] {
        let before = original::ByteCount::from(raw);
        let after = adapted::ByteCount::from(raw);
        assert_eq!(before.get(), u64::from(raw));
        assert_eq!(after.get(), before.get());
    }
}

#[test]
fn native_width_inputs_match_the_standard_exact_conversion_on_this_target() {
    for raw in [0_usize, 1, 255, usize::MAX / 2, usize::MAX] {
        let before = original::ByteCount::try_from(raw);
        let after = adapted::ByteCount::try_from(raw);
        let expected = u64::try_from(raw).ok();
        assert_eq!(before.ok().map(original::ByteCount::get), expected);
        assert_eq!(after.ok().map(adapted::ByteCount::get), expected);
        assert_eq!(before.is_err(), after.is_err());
    }
}

#[test]
fn native_width_outputs_match_the_standard_exact_conversion_on_this_target() {
    for raw in support::VALUES {
        let before = usize::try_from(original::ByteCount::new(raw));
        let after = usize::try_from(adapted::ByteCount::new(raw));
        let expected = usize::try_from(raw).map_err(|_| ());
        assert_eq!(before.map_err(|_| ()), expected);
        assert_eq!(after.map_err(|_| ()), expected);
    }
}

#[test]
fn representable_native_values_round_trip_without_truncation() {
    for raw in [0_usize, 1, 1_024, usize::MAX / 2, usize::MAX] {
        let (Ok(before), Ok(after)) = (
            original::ByteCount::try_from(raw),
            adapted::ByteCount::try_from(raw),
        ) else {
            assert!(u64::try_from(raw).is_err());
            continue;
        };
        assert_eq!(usize::try_from(before), Ok(raw));
        assert_eq!(usize::try_from(after), Ok(raw));
        assert_eq!(before.get(), after.get());
    }
}

#[test]
fn by_value_getters_and_fallible_conversion_signatures_are_unchanged() {
    let before_get: fn(original::ByteCount) -> u64 = original::ByteCount::get;
    let after_get: fn(adapted::ByteCount) -> u64 = adapted::ByteCount::get;
    let before_input: fn(usize) -> Result<original::ByteCount, original::ByteCountOverflow> =
        original::ByteCount::try_from;
    let after_input: fn(usize) -> Result<adapted::ByteCount, adapted::ByteCountOverflow> =
        adapted::ByteCount::try_from;
    let before_output: fn(original::ByteCount) -> Result<usize, original::ByteCountOverflow> =
        usize::try_from;
    let after_output: fn(adapted::ByteCount) -> Result<usize, adapted::ByteCountOverflow> =
        usize::try_from;
    let before = before_input(19).unwrap();
    let after = after_input(19).unwrap();
    assert_eq!(before_get(before), after_get(after));
    assert_eq!(before_output(before), Ok(19));
    assert_eq!(after_output(after), Ok(19));
}
