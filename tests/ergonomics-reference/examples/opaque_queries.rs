//! Inspect completed failures without copying their reasons or payloads.

use ergonomics_reference::consumer::{
    process_batch_builder, ConsumerOptions, Decision, Delivery, Topic,
};
use ergonomics_reference::opaque_queries::DeadLetterQueryExt;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let topic: Topic = "orders.created".parse()?;
    let deliveries = [
        Delivery::new(40.into(), b"accepted", 1)?,
        Delivery::new(41.into(), b"invalid", 1)?,
        Delivery::new(42.into(), b"retry budget", 3)?,
        Delivery::new(43.into(), b"pending retry", 1)?,
        Delivery::new(44.into(), b"unprocessed", 1)?,
    ];
    let report = process_batch_builder()
        .topic(&topic)
        .records(&deliveries)
        .from_offset(40_u64)
        .options(ConsumerOptions::default())
        .handler(|delivery| match delivery.offset().into_inner() {
            41 => Decision::Reject(String::from("invalid schema")),
            42 | 43 => Decision::Retry(String::from("upstream unavailable")),
            _ => Decision::Ack,
        })
        .call()?;

    for failure in report.failures_from(41.into()).rev() {
        println!(
            "Terminal failure {}: {}",
            failure.delivery().offset(),
            failure.reason()
        );
    }
    for failure in report.dead_letters().exhausted_retries() {
        println!("Exhausted retries at {}", failure.delivery().offset());
    }
    println!(
        "Proposed checkpoint {}; unresolved deliveries {}",
        report.next_offset(),
        report.remaining().len(),
    );
    Ok(())
}
