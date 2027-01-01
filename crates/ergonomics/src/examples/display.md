Format a value using its fields.

## Use named fields

A single-field wrapper can also use `#[display(transparent)]` to forward formatting.

```rust
#[derive(ergonomics::Display)]
#[display("{topic}[{partition}]")]
struct Partition {
    topic: String,
    partition: i32,
}

let partition = Partition { topic: "audit.events".into(), partition: 3 };
assert_eq!(partition.to_string(), "audit.events[3]");
```

