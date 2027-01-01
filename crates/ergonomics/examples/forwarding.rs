//! Read a selected part of a composed value through authored Rust signatures.

use std::time::Duration;

#[derive(Clone, Copy)]
struct NetworkTimeouts {
    connect: Duration,
    read: Duration,
}

#[derive(Clone, Copy)]
struct WorkerOptions {
    network: NetworkTimeouts,
    attempts: u8,
}

#[ergonomics::forward(fields = network, copy)]
impl WorkerOptions {
    /// Time allowed for establishing a connection.
    #[must_use]
    pub const fn connect(self) -> Duration;

    /// Time allowed for the next incoming frame.
    #[must_use]
    pub const fn read(self) -> Duration;

    // Handwritten methods in this impl keep their ordinary implementation.
    pub fn attempts(&self) -> u8 {
        self.attempts
    }
}

const OPTIONS: WorkerOptions = WorkerOptions {
    network: NetworkTimeouts {
        connect: Duration::from_millis(100),
        read: Duration::from_secs(2),
    },
    attempts: 3,
};
const CONNECT: Duration = OPTIONS.connect();

struct Metadata {
    name: String,
    labels: Vec<String>,
}

struct Worker {
    metadata: Metadata,
    options: WorkerOptions,
}

#[ergonomics::forward(fields = metadata, borrow)]
impl Worker {
    /// Borrow the original name without copying its storage.
    pub fn name(&self) -> &str;

    #[forward(field = labels)]
    pub fn tags(&self) -> &[String];
}

fn main() {
    let worker = Worker {
        metadata: Metadata {
            name: "events".into(),
            labels: vec!["durable".into(), "ordered".into()],
        },
        options: OPTIONS,
    };

    let connect: fn(WorkerOptions) -> Duration = WorkerOptions::connect;
    assert_eq!(CONNECT, Duration::from_millis(100));
    assert_eq!(connect(worker.options), CONNECT);
    assert_eq!(worker.options.read(), Duration::from_secs(2));
    assert_eq!(worker.options.attempts(), 3);
    assert_eq!(worker.name(), "events");
    assert_eq!(worker.tags(), &["durable", "ordered"]);
    assert_eq!(worker.name().as_ptr(), worker.metadata.name.as_ptr());

    println!(
        "{}: connect {:?}, read {:?}, tags {:?}",
        worker.name(),
        worker.options.connect(),
        worker.options.read(),
        worker.tags(),
    );
}
