Borrow a fixed array of selected fields in declaration order.

## Read related counters

The optional count constant tracks the number of enabled fields in the group.

```rust
#[derive(ergonomics::FieldGroup)]
#[group(name = counts, item = &u32, count = COUNT)]
struct Metrics {
    #[group(counts)]
    queued: u32,
    #[group(counts)]
    active: u32,
}

let metrics = Metrics { queued: 4, active: 2 };
assert_eq!(metrics.counts(), [&4, &2]);
assert_eq!(Metrics::COUNT, 2);
```

