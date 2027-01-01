Initialize fields from their types or from explicit expressions.

## Set field defaults and override them when building

```rust
#[derive(ergonomics::Default, ergonomics::With)]
struct RetryOptions {
    #[default(3)]
    #[with]
    attempts: u32,
    #[default(200)]
    delay_ms: u64,
}

#[derive(ergonomics::Builder)]
struct Publish {
    #[builder(into)]
    topic: String,
    #[builder(default)]
    retry: RetryOptions,
}

let publish = Publish::builder().topic("audit.events").build();
assert_eq!(publish.retry.attempts, 3);
assert_eq!(publish.retry.delay_ms, 200);
let custom = RetryOptions::default().with_attempts(5);
let publish = Publish::builder().topic("audit.events").retry(custom).build();
assert_eq!(publish.retry.attempts, 5);
```

## Use a generic marker without a bound on its parameter

```rust
use core::marker::PhantomData;

struct Audit;

#[derive(ergonomics::Default)]
struct Cursor<Stream> {
    #[default(1)]
    next: u64,
    stream: PhantomData<Stream>,
    pending: Option<Stream>,
}

let cursor = Cursor::<Audit>::default();
assert_eq!(cursor.next, 1);
assert!(cursor.pending.is_none());
```

## Choose the default enum variant

```rust
#[derive(ergonomics::Default)]
enum RetryPolicy {
    Disabled,
    #[default]
    Backoff {
        #[default(3)]
        attempts: u32,
        #[default(200)]
        delay_ms: u64,
    },
}

let RetryPolicy::Backoff { attempts, delay_ms } = RetryPolicy::default() else {
    unreachable!();
};
assert_eq!((attempts, delay_ms), (3, 200));
```

