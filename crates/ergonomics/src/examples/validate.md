Check a borrowed record and return the first error.

## Check fields before the whole record

Call `.validate()` explicitly. Predicates borrow each field and evaluate their
error expressions only on failure.

```rust
#[derive(ergonomics::Default, ergonomics::Builder, ergonomics::Validate)]
#[default(builder)]
#[validate(error = &'static str, check(Self::ordered))]
struct Limits {
    #[builder(default = 8)]
    #[validate(predicate = |value| *value > 0, error = "must be positive")]
    batch: usize,
    #[builder(default = 32)]
    #[validate(predicate = |value| *value > 0, error = "must be positive")]
    buffer: usize,
}

impl Limits {
    fn ordered(&self) -> Result<(), &'static str> {
        if self.batch > self.buffer { Err("batch exceeds buffer") } else { Ok(()) }
    }
}

let defaults = Limits::default();
let built = Limits::builder().build();
assert_eq!((built.batch, built.buffer), (defaults.batch, defaults.buffer));
assert_eq!(defaults.validate(), Ok(()));
let candidate = Limits::builder().batch(64).build();
assert_eq!(candidate.validate(), Err("batch exceeds buffer"));
```

