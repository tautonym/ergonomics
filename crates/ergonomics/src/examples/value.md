Wrap, borrow, or extract the field of a newtype.

## Infallible conversion

```rust
#[derive(ergonomics::Value)]
#[value(from, as_ref, into_inner)]
struct RequestId(u64);

let id = RequestId::from(42_u64);
let number: &u64 = id.as_ref();
assert_eq!(*number, 42);
assert_eq!(id.into_inner(), 42);
```

## Reuse a checked constructor for parsing and conversion

```rust
#[derive(Debug, ergonomics::Error)]
#[error("topic must not be empty")]
struct TopicError;

#[derive(Debug, ergonomics::Value, ergonomics::Display)]
#[display(transparent)]
#[value(
    try_from = Self::new,
    from_str = Self::new,
    error = TopicError,
    as_ref(deref),
    into_inner,
)]
struct Topic(String);

impl Topic {
    fn new(value: impl Into<String>) -> Result<Self, TopicError> {
        let value = value.into();
        if value.is_empty() {
            return Err(TopicError);
        }
        Ok(Self(value))
    }
}

let topic: Topic = "audit.events".parse().unwrap();
let name: &str = topic.as_ref();
assert_eq!(name, "audit.events");
assert_eq!(topic.to_string(), "audit.events");
assert!(Topic::try_from(String::new()).is_err());
assert_eq!(topic.into_inner(), "audit.events");
```

