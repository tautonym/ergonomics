Inspect enum variants and extract payloads without losing a mismatched value.

## Check, borrow, and consume

```rust
use ergonomics::Variants;

#[derive(Variants)]
enum Event {
    #[variant(is, as_ref, try_into)]
    Record(Vec<u8>),
    #[variant(is, as_ref, try_into)]
    Retry { attempt: u32, after_ms: u64 },
    #[variant(is)]
    Shutdown,
}

let event = Event::Retry { attempt: 2, after_ms: 500 };
assert!(event.is_retry());
assert_eq!(event.as_retry(), Some((&2, &500)));
let event = event.try_into_record().err().expect("retry is retained");
assert_eq!(event.try_into_retry().ok(), Some((2, 500)));

let event = Event::Record(vec![1, 2, 3]);
assert!(event.is_record());
assert_eq!(event.as_record().map(Vec::len), Some(3));
assert_eq!(event.try_into_record().ok(), Some(vec![1, 2, 3]));
assert!(Event::Shutdown.is_shutdown());
```

