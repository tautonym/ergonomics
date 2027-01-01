use std::time::Duration;

#[derive(Debug, PartialEq, Eq)]
struct PreparedRecord {
    topic: String,
    payload: Vec<u8>,
    key: Option<String>,
    timeout: Duration,
}

#[derive(Debug, PartialEq, Eq)]
enum RecordError {
    EmptyTopic,
    EmptyPayload,
    ZeroTimeout,
}

/// Validate and prepare a record for a caller's transport.
#[ergonomics::builder]
fn prepare_record(
    #[builder(into)] topic: String,
    payload: Vec<u8>,
    #[builder(into)] key: Option<String>,
    #[builder(default = Duration::from_secs(5))] timeout: Duration,
) -> Result<PreparedRecord, RecordError> {
    if topic.is_empty() {
        return Err(RecordError::EmptyTopic);
    }
    if payload.is_empty() {
        return Err(RecordError::EmptyPayload);
    }
    if timeout.is_zero() {
        return Err(RecordError::ZeroTimeout);
    }
    Ok(PreparedRecord {
        topic,
        payload,
        key,
        timeout,
    })
}

fn main() -> Result<(), RecordError> {
    let record = prepare_record_builder()
        .topic("audit.events")
        .payload(b"user.created".to_vec())
        .key("workspace-42")
        .call()?;

    // The existing positional API keeps its signature and validation.
    let direct = prepare_record(
        String::from("audit.events"),
        b"user.created".to_vec(),
        Some(String::from("workspace-42")),
        Duration::from_secs(5),
    )?;
    assert_eq!(record, direct);

    println!(
        "Prepared {} bytes for {} (key: {}, timeout: {}s)",
        record.payload.len(),
        record.topic,
        record.key.as_deref().unwrap_or("none"),
        record.timeout.as_secs(),
    );
    Ok(())
}
