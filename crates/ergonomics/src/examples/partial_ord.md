Preserve incomparable results from field comparisons.

## Compare floating-point scores

```rust
#[derive(ergonomics::PartialEq, ergonomics::PartialOrd)]
struct Score(f64);

assert!(Score(2.0) < Score(3.0));
assert_eq!(Score(f64::NAN).partial_cmp(&Score(3.0)), None);
```

