use std::error::Error as StdError;
use std::io::{self, Write};

#[derive(ergonomics::Access, ergonomics::Builder, ergonomics::Display)]
#[display("{topic}[{partition}]")]
struct PublishRequest {
    #[builder(into)]
    #[get(deref)]
    topic: String,
    #[builder(default = 0)]
    #[get(copy)]
    partition: i32,
    #[get(deref)]
    payload: Vec<u8>,
}

#[derive(Debug, ergonomics::Error)]
enum PublishError {
    #[error("topic must not be empty")]
    EmptyTopic,
    #[error("invalid partition {partition} for {topic}")]
    InvalidPartition { topic: String, partition: i32 },
    #[error("could not write record: {0}")]
    Write(#[from] io::Error),
}

fn publish(request: &PublishRequest, writer: &mut impl Write) -> Result<(), PublishError> {
    if request.topic().is_empty() {
        return Err(PublishError::EmptyTopic);
    }
    if request.partition() < 0 {
        return Err(PublishError::InvalidPartition {
            topic: request.topic().to_owned(),
            partition: request.partition(),
        });
    }
    writer.write_all(request.payload())?;
    Ok(())
}

struct Disconnected;

impl Write for Disconnected {
    fn write(&mut self, _buffer: &[u8]) -> io::Result<usize> {
        Err(io::Error::new(
            io::ErrorKind::BrokenPipe,
            "peer disconnected",
        ))
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn main() {
    let request = PublishRequest::builder()
        .topic("audit.events")
        .payload(b"user.created".to_vec())
        .build();

    let mut output = Vec::new();
    publish(&request, &mut output).expect("in-memory write");
    println!("Published {} bytes to {request}", output.len());

    let error = publish(&request, &mut Disconnected).expect_err("simulated disconnected peer");
    println!("{error}");
    let cause = error.source().expect("explicit I/O source");
    let io_error = cause
        .downcast_ref::<io::Error>()
        .expect("unchanged I/O error");
    println!("Cause: {cause} ({:?})", io_error.kind());

    let invalid = PublishRequest::builder()
        .topic("audit.events")
        .partition(-1)
        .payload(Vec::new())
        .build();
    let error = publish(&invalid, &mut output).expect_err("invalid partition");
    println!("{error}");
    assert!(error.source().is_none());
}
