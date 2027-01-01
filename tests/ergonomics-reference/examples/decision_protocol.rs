use ergonomics_reference::consumer::{ConsumerOptions, Delivery, DeliveryBatchExt, Offset, Topic};
use ergonomics_reference::decision_protocol::{decision_view, decode_decision};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let topic: Topic = "orders.created".parse()?;
    let records = [
        Delivery::new(30_u64.into(), b"ready", 1)?,
        Delivery::new(31_u64.into(), b"busy", 1)?,
        Delivery::new(32_u64.into(), b"invalid", 1)?,
    ];

    // The application chooses to decode every decision before its first handler
    // call. A malformed later code therefore prevents all handler effects here.
    let decoded = [
        ("accepted", None),
        ("retry-later", Some(" upstream busy ")),
        ("dead-letter", Some(" invalid payload ")),
    ]
    .into_iter()
    .map(|(code, reason)| decode_decision(code, reason))
    .collect::<Result<Vec<_>, _>>()?;
    for decision in &decoded {
        let view = decision_view(decision);
        println!("canonical {}: {:?}", view.code(), view.reason());
    }

    let mut decisions = decoded.into_iter();
    let first = records.process_batch(
        &topic,
        Offset::from(30),
        |_| decisions.next().expect("one decision per visited record"),
        ConsumerOptions::default(),
    )?;
    assert_eq!(first.next_offset(), Offset::from(31));
    assert_eq!(first.handled(), 2);
    let retry = first
        .status()
        .as_retry()
        .expect("retry-later stops this batch");
    assert_eq!(retry.reason(), " upstream busy ");

    // A caller would schedule the explicit redelivery after the returned delay.
    // The reference advances deterministically, retaining the untouched suffix.
    let resumed_records = [retry.redelivery(), first.remaining()[1]];
    let mut resumed_decisions = [
        decode_decision("ack", None)?,
        decisions.next().expect("unconsumed rejection"),
    ]
    .into_iter();
    let resumed = resumed_records.process_batch(
        &topic,
        first.next_offset(),
        |_| resumed_decisions.next().expect("explicit resumed decision"),
        ConsumerOptions::default(),
    )?;
    assert!(resumed.status().is_complete());
    assert_eq!(resumed.next_offset(), Offset::from(33));
    assert_eq!(resumed.dead_letters().len(), 1);
    let output = &resumed.dead_letters()[0];
    assert_eq!(output.delivery().payload(), b"invalid");
    assert_eq!(output.reason(), " invalid payload ");
    println!(
        "dead letter at {}: {:?}; proposed next offset {} after durable routing",
        output.delivery().offset(),
        output.reason(),
        resumed.next_offset(),
    );
    Ok(())
}
