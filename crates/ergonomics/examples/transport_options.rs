use std::time::Duration;

#[derive(Debug, ergonomics::Default)]
enum RetryPolicy {
    Disabled,
    #[default]
    Backoff {
        #[default(3)]
        attempts: u8,
        #[default(Duration::from_millis(100))]
        initial_delay: Duration,
    },
}

#[derive(Debug, ergonomics::Default, ergonomics::With)]
struct TransportOptions {
    #[default(Duration::from_secs(5))]
    #[with]
    connect_timeout: Duration,
    #[default(1_048_576)]
    #[with]
    max_frame: usize,
    #[default(8_388_608)]
    max_buffered: usize,
    #[with]
    retry: RetryPolicy,
}

// Default policy belongs to TransportOptions. The builder selects it for
// the whole options value when the caller omits that input.
#[derive(ergonomics::Builder)]
struct PublishRequest {
    #[builder(into)]
    topic: String,
    payload: Vec<u8>,
    #[builder(default)]
    options: TransportOptions,
}

#[derive(Debug, ergonomics::Error)]
enum PlanError {
    #[error("endpoint must not be empty")]
    EmptyEndpoint,
    #[error("frame limit must be greater than zero")]
    EmptyFrame,
    #[error("buffered limit must be at least the frame limit")]
    InsufficientBuffer,
}

struct ConnectionPlan {
    endpoint: String,
    options: TransportOptions,
}

#[ergonomics::builder]
impl ConnectionPlan {
    #[builder]
    fn new(
        #[builder(into)] endpoint: String,
        #[builder(default)] options: TransportOptions,
    ) -> Result<Self, PlanError> {
        if endpoint.trim().is_empty() {
            return Err(PlanError::EmptyEndpoint);
        }
        if options.max_frame == 0 {
            return Err(PlanError::EmptyFrame);
        }
        if options.max_buffered < options.max_frame {
            return Err(PlanError::InsufficientBuffer);
        }
        Ok(Self { endpoint, options })
    }
}

fn main() -> Result<(), PlanError> {
    let request = PublishRequest::builder()
        .topic("audit.events")
        .payload(vec![1, 2, 3])
        .build();
    let plan = ConnectionPlan::builder()
        .endpoint("broker.example:9092")
        .build()?;

    assert_eq!(request.options.max_frame, plan.options.max_frame);
    assert_eq!(plan.options.connect_timeout, Duration::from_secs(5));
    match plan.options.retry {
        RetryPolicy::Backoff {
            attempts,
            initial_delay,
        } => {
            assert_eq!(attempts, 3);
            assert_eq!(initial_delay, Duration::from_millis(100));
            println!(
                "{}: {} attempts, {} ms initial retry delay",
                plan.endpoint,
                attempts,
                initial_delay.as_millis(),
            );
        }
        RetryPolicy::Disabled => panic!("the default retry policy is Backoff"),
    }
    println!(
        "{}: {} bytes with a {}-byte frame limit",
        request.topic,
        request.payload.len(),
        request.options.max_frame,
    );

    let custom = TransportOptions::default()
        .with_connect_timeout(Duration::from_secs(2))
        .with_retry(RetryPolicy::Disabled);
    let custom_plan = ConnectionPlan::builder()
        .endpoint("local-broker:9092")
        .options(custom)
        .build()?;
    assert!(matches!(custom_plan.options.retry, RetryPolicy::Disabled));
    assert_eq!(custom_plan.options.connect_timeout, Duration::from_secs(2));
    println!("{}: custom options accepted", custom_plan.endpoint);

    let invalid = ConnectionPlan::builder()
        .endpoint("broker.example:9092")
        .options(TransportOptions::default().with_max_frame(0))
        .build();
    match invalid {
        Err(error) => println!("Rejected by the constructor: {error}"),
        Ok(_) => panic!("supplied options must still pass constructor validation"),
    }
    Ok(())
}
