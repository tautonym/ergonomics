use std::time::Duration;

use ergonomics_reference::consumer::{
    process_batch_builder, ConsumerOptions, Decision, Delivery, DeliveryBatchExt, Offset, Topic,
};

fn handle(delivery: &Delivery<'_>) -> Decision {
    match delivery.payload() {
        b"busy" if delivery.attempt() == 1 => Decision::Retry("upstream busy".into()),
        b"invalid" => Decision::Reject("invalid event format".into()),
        _ => Decision::Ack,
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let topic: Topic = "orders.created".parse()?;
    let records = [
        Delivery::builder()
            .offset(100_u64)
            .payload(b"ready")
            .build()?,
        Delivery::builder()
            .offset(101_u64)
            .payload(b"busy")
            .build()?,
        Delivery::builder()
            .offset(102_u64)
            .payload(b"invalid")
            .build()?,
    ];
    let options = ConsumerOptions::default().with_retry_delay(Duration::from_millis(250));
    let first = process_batch_builder()
        .topic(&topic)
        .records(&records)
        .from_offset(100_u64)
        .handler(handle)
        .options(options.clone())
        .call()?;

    assert_eq!(first.handled(), 2);
    assert_eq!(first.next_offset(), Offset::from(101));
    assert_eq!(first.remaining().len(), 2);
    println!(
        "{}: handled {}, proposed next offset {}, retained {} deliveries",
        first.topic(),
        first.handled(),
        first.next_offset(),
        first.remaining().len(),
    );

    let retry = first.status().as_retry().expect("busy requests a retry");
    println!(
        "retry offset {}: attempt {} after {} ms ({})",
        retry.delivery().offset(),
        retry.next_attempt(),
        retry.after().as_millis(),
        retry.reason(),
    );

    // A real caller schedules this later. The reference proceeds deterministically
    // and replaces the failed delivery with its explicit next attempt.
    let resumed_records = [retry.redelivery(), first.remaining()[1]];
    let resumed = resumed_records.process_batch(&topic, first.next_offset(), handle, options)?;

    assert!(resumed.status().is_complete());
    assert_eq!(resumed.next_offset(), Offset::from(103));
    assert_eq!(resumed.dead_letters().len(), 1);
    assert_eq!(resumed.dead_letters()[0].delivery().payload(), b"invalid");
    assert!(!resumed.dead_letters()[0].attempts_exhausted());
    for output in resumed.dead_letters() {
        println!(
            "dead-letter output at {}: {} bytes ({})",
            output.delivery().offset(),
            output.delivery().payload().len(),
            output.reason(),
        );
    }
    println!(
        "resumed: handled {}, proposed next offset {} after durable output routing",
        resumed.handled(),
        resumed.next_offset(),
    );
    Ok(())
}
