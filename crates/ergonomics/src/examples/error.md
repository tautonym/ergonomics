Implement error messages, conversions, and causal chains. Supply `Debug` separately.

## Convert an error and retain its source

```rust
use std::error::Error as _;

#[derive(Debug, ergonomics::Error)]
enum PublishError {
    #[error("topic must not be empty")]
    EmptyTopic,
    #[error("write failed: {0}")]
    Write(#[from] std::io::Error),
}

let error = PublishError::from(std::io::Error::other("offline"));
assert_eq!(error.to_string(), "write failed: offline");
assert!(error.source().unwrap().is::<std::io::Error>());
assert_eq!(PublishError::EmptyTopic.to_string(), "topic must not be empty");
```

## Convert a borrowed value without making it a source

```rust
#[derive(Debug, ergonomics::Error)]
#[error("unknown destination: {0}")]
struct UnknownDestination<'a>(#[from(no_source)] &'a str);

let input = String::from("archive");
let error = UnknownDestination::from(input.as_str());
assert_eq!(error.to_string(), "unknown destination: archive");
assert!(core::error::Error::source(&error).is_none());
```

