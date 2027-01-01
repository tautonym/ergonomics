//! Read selected fields in constants while preserving each receiver contract.

#![deny(warnings)]
#![forbid(unsafe_code)]

use std::time::Duration;

#[derive(Clone, Copy, ergonomics::Access, ergonomics::With)]
struct RetryPolicy {
    #[get(copy, const_fn, receiver = self)]
    #[with(const_fn)]
    attempts: u8,
    #[get(copy, const_fn, receiver = self)]
    interval: Duration,
}

#[derive(ergonomics::Access)]
struct Label<const N: usize> {
    #[get(const_fn)]
    bytes: [u8; N],
    #[get(copy, const_fn)]
    revision: u16,
}

const POLICY: RetryPolicy = RetryPolicy {
    attempts: 3,
    interval: Duration::from_millis(250),
};
const ATTEMPTS: u8 = POLICY.with_attempts(5).attempts();
const INTERVAL: Duration = POLICY.interval();
const LABEL: Label<5> = Label {
    bytes: *b"audit",
    revision: 7,
};
const LABEL_BYTES: &[u8; 5] = LABEL.bytes();
const REVISION: u16 = LABEL.revision();

fn main() {
    assert_eq!(ATTEMPTS, 5);
    assert_eq!(INTERVAL, Duration::from_millis(250));
    assert_eq!(LABEL_BYTES, b"audit");
    assert_eq!(REVISION, 7);

    // Function-item types make the chosen receiver observable to callers.
    let attempts: fn(RetryPolicy) -> u8 = RetryPolicy::attempts;
    let revision: fn(&Label<5>) -> u16 = Label::revision;
    assert_eq!(attempts(POLICY), 3);
    assert_eq!(revision(&LABEL), 7);
    println!("Const retry policy: {ATTEMPTS} attempts at {INTERVAL:?}; label revision {REVISION}");
}
