Expose a field by reference, by value, or through a consuming method.

## Borrow, copy, and move

```rust
use ergonomics::{Access, Builder};

#[derive(Access, Builder)]
struct Record {
    #[builder(into)]
    #[get(deref)]
    topic: String,
    #[get(deref)]
    #[into]
    payload: Vec<u8>,
    #[builder(default = 3)]
    #[get(copy)]
    attempts: u8,
}

let record = Record::builder()
    .topic("audit.events")
    .payload(vec![1, 2, 3])
    .build();
let topic: &str = record.topic();
assert_eq!(topic, "audit.events");
assert_eq!(record.attempts(), 3);
assert_eq!(record.payload(), &[1, 2, 3]);
let bytes: Vec<u8> = record.into_payload();
assert_eq!(bytes, [1, 2, 3]);
```

## Optional views and visibility

```rust
#[derive(ergonomics::Access)]
pub struct Request {
    #[get(option_deref)]
    label: Option<String>,
    #[get(option_ref, vis = pub(crate))]
    attempts: Option<u32>,
}

let request = Request { label: Some("audit".into()), attempts: None };
assert_eq!(request.label(), Some("audit"));
assert_eq!(request.attempts(), None);
```

## Constant expressions

```rust
#[derive(Clone, Copy, ergonomics::Access)]
struct RetryPolicy {
    #[get(copy, const_fn, receiver = self)]
    attempts: u8,
    #[get(const_fn)]
    interval_ms: u64,
}

const POLICY: RetryPolicy = RetryPolicy { attempts: 3, interval_ms: 250 };
const ATTEMPTS: u8 = POLICY.attempts();
const INTERVAL: &u64 = POLICY.interval_ms();
assert_eq!(ATTEMPTS, 3);
assert_eq!(*INTERVAL, 250);
let read: fn(RetryPolicy) -> u8 = RetryPolicy::attempts;
assert_eq!(read(POLICY), 3);
```

## Tuple fields with explicit method names

```rust
#[derive(ergonomics::Access)]
pub struct Batch<T>(
    #[get(deref, name = items)]
    #[into(name = into_inner)]
    Vec<T>,
);

let batch = Batch(vec![1, 2, 3]);
assert_eq!(batch.items(), &[1, 2, 3]);
assert_eq!(batch.into_inner(), [1, 2, 3]);
```

