//! Build a record, read borrowed views, and hand off its owned payload.

#[derive(ergonomics::Access, ergonomics::Builder, ergonomics::With)]
struct BrokerRecord {
    #[builder(into)]
    #[get(deref)]
    topic: String,

    #[get(deref)]
    #[into]
    payload: Vec<u8>,

    #[builder(into)]
    #[get]
    key: Option<String>,

    #[builder(default = 0)]
    #[get(copy)]
    #[with]
    partition: u32,
}

fn main() {
    let record = BrokerRecord::builder()
        .topic("audit.events")
        .payload(b"user.created".to_vec())
        .key("workspace-42")
        .build()
        .with_partition(3);

    // String and Vec inputs stay owned by the record; views borrow their data.
    let topic: &str = record.topic();
    let payload: &[u8] = record.payload();
    println!(
        "Reading {} bytes from {} partition {} (key: {})",
        payload.len(),
        topic,
        record.partition(),
        record.key().as_deref().unwrap_or("none"),
    );

    // The receiver is consumed and the selected Vec is moved out unchanged.
    let original_buffer = record.payload().as_ptr();
    let payload = record.into_payload();
    assert_eq!(payload.as_ptr(), original_buffer);
    assert_eq!(payload, b"user.created");
    println!("Transferred {} owned bytes", payload.len());
}
