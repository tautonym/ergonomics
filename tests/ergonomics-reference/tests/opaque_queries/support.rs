use ergonomics_reference::consumer::{
    process_batch, BatchReport, ConsumerOptions, DeadLetter, Decision, Delivery, Offset, Topic,
};

pub(super) fn deliveries<'payload>(payloads: [&'payload [u8]; 6]) -> [Delivery<'payload>; 6] {
    std::array::from_fn(|index| {
        Delivery::new(
            Offset::from(40 + index as u64),
            payloads[index],
            if index == 2 { 3 } else { 1 },
        )
        .unwrap()
    })
}

pub(super) fn records() -> [Delivery<'static>; 6] {
    deliveries([
        b"accepted",
        b"rejected",
        b"retry-budget",
        b"rejected-later",
        b"retry-pending",
        b"unprocessed",
    ])
}

pub(super) fn decide(delivery: &Delivery<'_>) -> Decision {
    match delivery.offset().into_inner() {
        41 | 43 => Decision::Reject(String::from("same reason")),
        42 => Decision::Retry(String::from("same reason")),
        44 => Decision::Retry(String::from("temporarily busy")),
        _ => Decision::Ack,
    }
}

pub(super) fn report<'payload>(
    topic: &'payload Topic,
    records: &'payload [Delivery<'payload>],
) -> BatchReport<'payload> {
    process_batch(
        topic,
        records,
        Offset::from(40),
        decide,
        ConsumerOptions::default(),
    )
    .unwrap()
}

pub(super) fn offsets<'view, 'payload>(
    failures: impl Iterator<Item = &'view DeadLetter<'payload>>,
) -> Vec<u64>
where
    'payload: 'view,
{
    failures
        .map(|failure| failure.delivery().offset().into_inner())
        .collect()
}
