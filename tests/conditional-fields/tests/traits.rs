use core::hash::{Hash, Hasher};
use ergonomics_conditional_fixture::traits::{Diagnostic, Handle, Key};
use std::collections::hash_map::DefaultHasher;

fn clone_value<T: Clone>(value: &T) -> T {
    value.clone()
}

fn copied<T: Copy>(value: T) -> (T, T) {
    (value, value)
}

#[test]
fn bounds_follow_selected_fields_instead_of_generic_parameters() {
    #[cfg(feature = "telemetry")]
    let value = Handle::<u8>::default();
    #[cfg(not(feature = "telemetry"))]
    let value = Handle::<ergonomics_conditional_fixture::traits::Opaque>::default();
    let (left, right) = copied(clone_value(&value));
    assert_eq!((left.number, right.number), (7, 7));
    #[cfg(feature = "telemetry")]
    {
        assert_eq!(left.payload, 0);
        assert_eq!(format!("{left:?}"), "Handle { number: 7, payload: 0, .. }");
    }
    #[cfg(not(feature = "telemetry"))]
    assert_eq!(format!("{left:?}"), "Handle { number: 7, .. }");
}

#[test]
fn selected_key_fields_keep_ordinary_comparison_semantics() {
    let first = Key::default();
    let mut second = clone_value(&first);
    assert_eq!(first, second);
    second.number = 9;
    assert!(first < second);
    assert_eq!(first.cmp(&second), core::cmp::Ordering::Less);
    let (left, right) = copied(first);
    assert_eq!(left, right);
}

#[test]
fn hashing_reads_selected_fields_in_declaration_order() {
    let value = Key::default();
    let mut actual = DefaultHasher::new();
    value.hash(&mut actual);
    let mut expected = DefaultHasher::new();
    value.number.hash(&mut expected);
    #[cfg(feature = "telemetry")]
    value.metric.hash(&mut expected);
    #[cfg(feature = "compression")]
    value.codec.hash(&mut expected);
    assert_eq!(actual.finish(), expected.finish());
}

#[test]
fn conditional_debug_policies_are_expanded_before_generation() {
    let value = Diagnostic {
        detail: 11,
        #[cfg(feature = "compression")]
        codec: ergonomics_conditional_fixture::traits::Opaque,
    };
    let output = format!("{value:?}");
    #[cfg(feature = "telemetry")]
    assert!(output.contains("detail: 11"));
    #[cfg(not(feature = "telemetry"))]
    assert!(output.contains("detail: \"[redacted]\""));
    #[cfg(feature = "compression")]
    assert!(output.contains("codec: \"[redacted]\""));
    #[cfg(not(feature = "compression"))]
    assert!(!output.contains("codec"));
    assert_eq!(value.detail, 11);
}
