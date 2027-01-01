use ergonomics::{Access, Builder, Variants};

#[derive(Access, Builder)]
struct Record {
    #[builder(into)]
    #[get(deref)]
    topic: String,
    #[get(deref)]
    #[into]
    payload: Vec<u8>,
}

#[derive(Variants)]
enum RecordEvent {
    #[variant(is, as_ref, try_into)]
    Record(Record),
    #[variant(is)]
    Closed,
}

#[test]
fn builders_and_accessors_compose_with_enum_projection_helpers() {
    let event = RecordEvent::Record(
        Record::builder()
            .topic("audit.events")
            .payload(vec![1, 2, 3])
            .build(),
    );
    assert!(event.is_record());
    let record = event.as_record().expect("record view");
    assert_eq!(record.topic(), "audit.events");
    assert_eq!(record.payload(), [1, 2, 3]);
    let allocation = record.payload().as_ptr();
    let Ok(record) = event.try_into_record() else {
        panic!("record ownership");
    };
    let payload = record.into_payload();
    assert_eq!(payload.as_ptr(), allocation);
    assert_eq!(payload, [1, 2, 3]);
    assert!(RecordEvent::Closed.is_closed());
}
