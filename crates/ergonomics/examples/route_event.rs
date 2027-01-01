//! Borrow an event payload, then route ownership without discarding mismatches.

#[derive(ergonomics::Access, ergonomics::Builder)]
struct Record {
    #[builder(into)]
    #[get(deref)]
    topic: String,
    #[get(deref)]
    #[into]
    payload: Vec<u8>,
}

#[derive(ergonomics::Variants)]
enum Event {
    #[variant(is, as_ref, try_into)]
    Record(Record),
    #[variant(is, as_ref, try_into)]
    Retry { attempt: u8, delay_ms: u64 },
    #[variant(is)]
    Shutdown,
}

fn route(event: Event) {
    if let Some(record) = event.as_record() {
        println!(
            "Inspecting {} bytes for {}",
            record.payload().len(),
            record.topic()
        );
    }

    let event = match event.try_into_record() {
        Ok(record) => {
            let original_buffer = record.payload().as_ptr();
            let payload = record.into_payload();
            assert_eq!(payload.as_ptr(), original_buffer);
            println!("Transferred {} owned bytes", payload.len());
            return;
        }
        Err(event) => event,
    };

    // A failed record extraction returns the same event, including its payload.
    let event = match event.try_into_retry() {
        Ok((attempt, delay_ms)) => {
            println!("Retry {attempt} after {delay_ms}ms");
            return;
        }
        Err(event) => event,
    };

    assert!(event.is_shutdown());
    println!("Shutdown event retained through both mismatches");
}

fn main() {
    route(Event::Record(
        Record::builder()
            .topic("audit.events")
            .payload(b"user.created".to_vec())
            .build(),
    ));
    route(Event::Retry {
        attempt: 2,
        delay_ms: 250,
    });
    route(Event::Shutdown);
}
