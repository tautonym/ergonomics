use ergonomics_reference::consumer::{ConsumerOptions, Decision, Delivery, Topic};
use ergonomics_reference::consumer_registry::{ConsumerRegistry, RegistryError};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let topic: Topic = "orders.created".parse()?;
    let mut registry = ConsumerRegistry::new();
    registry.register("  BILLING  ", &topic)?;
    assert!(core::ptr::eq(registry.topic("billing")?, &topic));

    let duplicate = registry.register("Billing", &topic).unwrap_err();
    assert!(matches!(duplicate, RegistryError::DuplicateName { .. }));
    println!("{duplicate}");

    let invalid = registry
        .register(String::from("  Billing!  "), &topic)
        .unwrap_err();
    let RegistryError::InvalidName(rejection) = invalid else {
        panic!("expected a checked-name rejection");
    };
    let (candidate, cause) = rejection.into_parts();
    assert_eq!(candidate, "billing!");
    println!("Recovered normalized candidate {candidate:?}: {cause}");

    let records = [
        Delivery::builder()
            .offset(7_u64)
            .payload(b"created")
            .build()?,
        Delivery::builder()
            .offset(8_u64)
            .payload(b"updated")
            .build()?,
    ];
    let report = registry.process(
        "\tBILLING\n",
        &records,
        7_u64.into(),
        |delivery| {
            if delivery.offset().into_inner() == 7 {
                Decision::Ack
            } else {
                Decision::Retry("ledger is busy".into())
            }
        },
        ConsumerOptions::default(),
    )?;
    let retry = report.status().as_retry().expect("second delivery retries");
    assert_eq!(report.next_offset().into_inner(), 8);
    assert_eq!(retry.redelivery().attempt(), 2);
    assert!(core::ptr::eq(
        retry.redelivery().payload(),
        records[1].payload()
    ));
    println!(
        "Topic {}; proposed next offset {}; retry attempt {} after {:?}",
        report.topic(),
        report.next_offset(),
        retry.next_attempt(),
        retry.after(),
    );
    println!("The caller completes durability work before persisting that checkpoint.");
    Ok(())
}
