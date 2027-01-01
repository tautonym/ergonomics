#[derive(Debug, ergonomics::Error)]
enum TopicError {
    #[error("topic must not be empty")]
    Empty,
    #[error("topic contains unsupported characters: {0}")]
    Invalid(String),
}

#[derive(Debug, ergonomics::Value, ergonomics::Display)]
#[value(try_from = Self::new, from_str = Self::new, error = TopicError, as_ref(deref))]
#[display(transparent)]
struct Topic(String);

impl Topic {
    fn new(input: impl Into<String>) -> Result<Self, TopicError> {
        let input = input.into();
        let name = input.trim();
        if name.is_empty() {
            return Err(TopicError::Empty);
        }
        if !name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
        {
            return Err(TopicError::Invalid(input));
        }
        Ok(Self(name.to_owned()))
    }
}

#[derive(Debug, ergonomics::Error)]
enum BatchError {
    #[error("batch must contain at least one byte")]
    Empty,
    #[error("batch has {bytes} bytes but the limit is {maximum}")]
    TooLarge { bytes: usize, maximum: usize },
    #[error("attempt count must be greater than zero")]
    NoAttempts,
}

#[derive(Debug, ergonomics::Error)]
enum ExampleError {
    #[error(transparent)]
    Topic(#[from] TopicError),
    #[error(transparent)]
    Batch(#[from] BatchError),
}

struct CheckedBatch<'a, T: ?Sized, const N: usize> {
    topic: Topic,
    context: &'a T,
    bytes: &'a [u8; N],
    attempts: u8,
}

#[ergonomics::builder]
impl<'a, T: ?Sized, const N: usize> CheckedBatch<'a, T, N>
where
    T: 'a,
{
    #[builder]
    fn checked(
        topic: Topic,
        context: &'a T,
        payload: &'a [u8; N],
        #[builder(default = N)] maximum: usize,
        #[builder(default = 3)] attempts: u8,
    ) -> Result<Self, BatchError> {
        if N == 0 {
            return Err(BatchError::Empty);
        }
        if N > maximum {
            return Err(BatchError::TooLarge { bytes: N, maximum });
        }
        if attempts == 0 {
            return Err(BatchError::NoAttempts);
        }
        Ok(Self {
            topic,
            context,
            bytes: payload,
            attempts,
        })
    }
}

fn main() -> Result<(), ExampleError> {
    let context = String::from("orders-worker");
    let payload = [0x10, 0x20, 0x30, 0x40];

    let batch = CheckedBatch::builder()
        .topic("  audit.events  ".parse()?)
        .context(context.as_str())
        .payload(&payload)
        .build()?;

    println!(
        "{}: {} bytes for {}, {} attempts",
        batch.topic,
        batch.bytes.len(),
        batch.context,
        batch.attempts,
    );

    // The ordinary constructor remains usable and applies the same validation.
    let direct = CheckedBatch::checked(
        "audit.events".parse()?,
        context.as_str(),
        &payload,
        payload.len(),
        3,
    )?;
    let built_topic: &str = batch.topic.as_ref();
    let direct_topic: &str = direct.topic.as_ref();
    assert_eq!(built_topic, direct_topic);
    assert!(core::ptr::eq(batch.context, direct.context));
    assert!(core::ptr::eq(batch.bytes, &payload));
    assert_eq!(batch.attempts, direct.attempts);

    let rejected = CheckedBatch::builder()
        .topic("audit.events".parse()?)
        .context(context.as_str())
        .payload(&payload)
        .maximum(2)
        .build();
    match rejected {
        Err(error) => println!("Rejected by the constructor: {error}"),
        Ok(_) => panic!("the constructor must reject the oversized batch"),
    }
    Ok(())
}
