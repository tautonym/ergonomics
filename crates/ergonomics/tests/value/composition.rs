use ergonomics::Value;

#[derive(Debug, PartialEq, Eq, ergonomics::Error)]
#[error("topic must contain non-whitespace text")]
struct TopicError;

#[derive(Debug, Value, ergonomics::Display)]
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
            Err(TopicError)
        } else {
            Ok(Self(value.to_owned()))
        }
    }
}

#[derive(ergonomics::Builder, ergonomics::Access, ergonomics::Display)]
#[display("{topic}[{partition}]")]
struct Request {
    #[get]
    topic: Topic,
    #[builder(default = 0)]
    partition: u16,
}

#[test]
fn checked_values_compose_with_builder_display_and_error() -> Result<(), TopicError> {
    let request = Request::builder()
        .topic("  audit.events  ".parse()?)
        .partition(3)
        .build();
    assert_eq!(request.to_string(), "audit.events[3]");
    let borrowed: &str = request.topic().as_ref();
    assert_eq!(borrowed, "audit.events");
    let owned = Topic::try_from(String::from("  metrics  "))?;
    assert_eq!(owned.into_inner(), "metrics");
    let failure = "  ".parse::<Topic>().expect_err("invalid topic");
    assert_eq!(failure, TopicError);
    assert_eq!(
        failure.to_string(),
        "topic must contain non-whitespace text"
    );
    Ok(())
}

#[derive(Value, ergonomics::Display)]
#[value(from, as_ref, into_inner)]
#[display(transparent)]
struct RequestId(u64);

#[derive(ergonomics::Builder)]
struct Identified {
    #[builder(into)]
    id: RequestId,
}

#[test]
fn explicit_raw_from_composes_with_an_into_builder_setter() {
    let request = Identified::builder().id(42u64).build();
    assert_eq!(request.id.to_string(), "42");
    assert_eq!(request.id.into_inner(), 42);
}
