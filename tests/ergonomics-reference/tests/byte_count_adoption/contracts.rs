use super::{adapted, original, support};
use std::error::Error;
use std::fmt::{self, Debug, Display, Write};
use std::hash::Hash;
use std::mem::{align_of, size_of};

#[test]
fn transparent_layout_and_public_trait_requirements_are_unchanged() {
    fn require_value<T, E>()
    where
        T: Copy
            + Clone
            + Debug
            + Default
            + Eq
            + Ord
            + Hash
            + From<u32>
            + From<u64>
            + Into<u64>
            + TryFrom<usize, Error = E>
            + Send
            + Sync,
        E: Error + Copy + Eq + Send + Sync,
    {
    }
    require_value::<original::ByteCount, original::ByteCountOverflow>();
    require_value::<adapted::ByteCount, adapted::ByteCountOverflow>();
    assert_eq!(size_of::<original::ByteCount>(), size_of::<u64>());
    assert_eq!(size_of::<adapted::ByteCount>(), size_of::<u64>());
    assert_eq!(align_of::<original::ByteCount>(), align_of::<u64>());
    assert_eq!(align_of::<adapted::ByteCount>(), align_of::<u64>());
}

#[test]
fn equality_order_and_hash_continue_to_use_the_exact_count() {
    for left in support::VALUES {
        let before = original::ByteCount::from(left);
        let after = adapted::ByteCount::from(left);
        assert_eq!(support::hash(&before), support::hash(&after));
        assert_eq!(support::hash(&after), support::hash(&left));
        for right in support::VALUES {
            assert_eq!(
                before == original::ByteCount::from(right),
                after == adapted::ByteCount::from(right)
            );
            assert_eq!(
                before.cmp(&original::ByteCount::from(right)),
                after.cmp(&adapted::ByteCount::from(right))
            );
        }
    }
}

#[test]
fn tuple_debug_default_and_copy_behavior_remain_visible_to_callers() {
    fn copy_twice<C: Copy>(value: C) -> [C; 2] {
        [value, value]
    }
    assert_eq!(original::ByteCount::default(), original::ByteCount::ZERO);
    assert_eq!(adapted::ByteCount::default(), adapted::ByteCount::ZERO);
    for raw in support::VALUES {
        let before = copy_twice(original::ByteCount::from(raw));
        let after = copy_twice(adapted::ByteCount::from(raw));
        assert_eq!(before[0].get(), after[1].get());
        assert_eq!(format!("{:?}", before[0]), format!("ByteCount({raw})"));
        assert_eq!(format!("{:?}", before[0]), format!("{:?}", after[0]));
    }
}

#[test]
fn conversion_errors_keep_unit_identity_debug_and_no_causal_source() {
    let before = original::ByteCountOverflow;
    let after = adapted::ByteCountOverflow;
    assert_eq!(before, original::ByteCountOverflow);
    assert_eq!(after, adapted::ByteCountOverflow);
    assert_eq!(format!("{before:?}"), "ByteCountOverflow");
    assert_eq!(format!("{before:?}"), format!("{after:?}"));
    assert!(before.source().is_none());
    assert!(after.source().is_none());
    assert_eq!(size_of::<original::ByteCountOverflow>(), 0);
    assert_eq!(size_of::<adapted::ByteCountOverflow>(), 0);
}

#[test]
fn error_text_keeps_outer_width_precision_alignment_and_padding_behavior() {
    fn formats(value: impl Display) -> [String; 6] {
        [
            format!("{value}"),
            format!("{value:>70}"),
            format!("{value:<70}"),
            format!("{value:.3}"),
            format!("{value:*^70.0}"),
            format!("{value:#}"),
        ]
    }
    let before = formats(original::ByteCountOverflow);
    let after = formats(adapted::ByteCountOverflow);
    assert_eq!(before, after);
    for text in after {
        assert_eq!(text, "byte-count conversion would lose information");
    }
}

#[test]
fn error_formatting_propagates_a_refusing_writers_error() {
    #[derive(Default)]
    struct RefusingWriter {
        calls: usize,
    }
    impl Write for RefusingWriter {
        fn write_str(&mut self, _: &str) -> fmt::Result {
            self.calls += 1;
            Err(fmt::Error)
        }
    }
    let mut before = RefusingWriter::default();
    let mut after = RefusingWriter::default();
    assert_eq!(
        write!(before, "{}", original::ByteCountOverflow),
        Err(fmt::Error)
    );
    assert_eq!(
        write!(after, "{}", adapted::ByteCountOverflow),
        Err(fmt::Error)
    );
    assert_eq!(before.calls, 1);
    assert_eq!(after.calls, 1);
}
