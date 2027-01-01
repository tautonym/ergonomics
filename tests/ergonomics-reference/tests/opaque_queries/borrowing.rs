use std::cell::Cell;

use ergonomics_reference::consumer::Topic;
use ergonomics_reference::opaque_queries::DeadLetterQueryExt;

use super::support::{deliveries, offsets, records, report};

#[test]
fn queries_borrow_the_original_failure_reason_and_payload() {
    let topic: Topic = "audit.events".parse().unwrap();
    let payloads: Vec<_> = (0..6).map(|index| vec![index; 5]).collect();
    let records = deliveries(std::array::from_fn(|index| payloads[index].as_slice()));
    let report = report(&topic, &records);
    let selected = report.dead_letters().exhausted_retries().next().unwrap();
    let stored = &report.dead_letters()[1];

    assert!(std::ptr::eq(selected, stored));
    assert_eq!(selected.reason().as_ptr(), stored.reason().as_ptr());
    assert_eq!(selected.delivery().payload().as_ptr(), payloads[2].as_ptr());
    assert_eq!(selected.delivery().payload(), payloads[2]);
    assert_eq!(selected.delivery().attempt(), 3);
}

#[test]
fn caller_adapters_can_stop_after_one_match() {
    let topic: Topic = "audit.events".parse().unwrap();
    let records = records();
    let report = report(&topic, &records);
    let observed = Cell::new(0);
    {
        let mut selected = report
            .failures_from(40.into())
            .inspect(|_| observed.set(observed.get() + 1));

        assert_eq!(observed.get(), 0);
        assert_eq!(selected.next().unwrap().delivery().offset(), 41.into());
        assert_eq!(observed.get(), 1);
    }
    assert_eq!(observed.get(), 1);
    assert_eq!(report.dead_letters().len(), 3);
}

#[test]
fn dropping_a_short_report_view_releases_its_borrow() {
    let topic: Topic = "audit.events".parse().unwrap();
    let records = records();
    let report = report(&topic, &records);

    {
        let selected = report.dead_letters().explicit_rejections();
        assert_eq!(offsets(selected), [41, 43]);
    }

    let owned = report.into_dead_letters();
    assert_eq!(owned.len(), 3);
    assert_eq!(offsets(owned.exhausted_retries()), [42]);
}
