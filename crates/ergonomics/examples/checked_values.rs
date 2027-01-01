#[derive(Debug, ergonomics::Error)]
enum TopicError {
    #[error("topic must not be empty")]
    Empty,
    #[error("topic {topic:?} contains unsupported characters")]
    Invalid { topic: String },
}

#[derive(Debug, ergonomics::Value, ergonomics::Display)]
#[value(
    try_from = Self::new,
    from_str = Self::new,
    error = TopicError,
    as_ref(deref),
    into_inner,
)]
#[display(transparent)]
struct Topic(String);

impl Topic {
    fn new(value: impl Into<String>) -> Result<Self, TopicError> {
        let value = value.into();
        let value = value.trim();
        if value.is_empty() {
            return Err(TopicError::Empty);
        }
        if !value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
        {
            return Err(TopicError::Invalid {
                topic: value.to_owned(),
            });
        }
        Ok(Self(value.to_owned()))
    }
}

#[derive(ergonomics::Value, ergonomics::Display)]
#[value(from, into_inner)]
#[display(transparent)]
struct RequestId(u64);

#[derive(ergonomics::Access, ergonomics::Builder, ergonomics::Display)]
#[display("request {id}: {topic}[{partition}]")]
struct PublishRequest {
    #[builder(into)]
    id: RequestId,
    #[get]
    topic: Topic,
    #[builder(default = 0)]
    partition: u16,
    #[get(deref)]
    payload: Vec<u8>,
}

fn main() -> Result<(), TopicError> {
    let topic = "  audit.events  ".parse()?;
    let request = PublishRequest::builder()
        .id(42u64)
        .topic(topic)
        .payload(b"user.created".to_vec())
        .build();

    println!("{request}");
    let name: &str = request.topic().as_ref();
    println!(
        "Borrowed topic: {name}; payload: {} bytes",
        request.payload().len()
    );

    let owned = Topic::try_from(String::from("metrics.cpu"))?;
    println!("Extracted topic: {}", owned.into_inner());

    let invalid = "bad topic".parse::<Topic>().expect_err("invalid topic");
    println!("Rejected: {invalid}");

    let empty = "  ".parse::<Topic>().expect_err("empty topic");
    println!("Rejected: {empty}");
    assert_eq!(request.id.into_inner(), 42);
    Ok(())
}
