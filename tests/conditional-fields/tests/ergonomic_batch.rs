//! Runtime cardinality and key availability follow every selected feature set.

use ergonomics_conditional_fixture::ergonomic_batch::{Limits, LimitsPatch, Readings};

#[test]
fn group_count_and_elements_follow_the_same_configuration() {
    let readings = Readings::default();
    let items = readings.readings();
    let count =
        usize::from(cfg!(feature = "telemetry")) + usize::from(cfg!(feature = "compression"));
    let total = if cfg!(feature = "telemetry") { 7 } else { 0 }
        + if cfg!(feature = "compression") { 11 } else { 0 };
    assert_eq!(Readings::READING_COUNT, count);
    assert_eq!(items.len(), count);
    assert_eq!(
        items
            .iter()
            .map(|reading| usize::from(reading.value()))
            .sum::<usize>(),
        total
    );
}

#[test]
fn pair_dispatch_and_predicates_use_only_active_fields() {
    let limits = LimitsPatch::try_from_pair("LIMIT", "2")
        .unwrap()
        .unwrap()
        .apply(Limits::default());
    assert_eq!(limits.validate(), Ok(()));
    assert_eq!(limits.adjusted(), 5);
    let optional = LimitsPatch::try_from_pair("TELEMETRY", "0").unwrap();
    #[cfg(feature = "telemetry")]
    {
        let invalid = optional.unwrap().apply(limits);
        assert_eq!(invalid.validate(), Err("telemetry"));
    }
    #[cfg(not(feature = "telemetry"))]
    assert!(optional.is_none());
}
