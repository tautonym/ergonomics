Normalize and check the private field of a newtype.

## Recover the normalized candidate on failure

Normalization runs before validation. Each step runs in declaration order until the first error.

```rust
#[derive(Debug, ergonomics::Validated, ergonomics::Value)]
#[validated(
    normalize(trim, lowercase),
    validate(not_empty, allowed),
    error = NameError,
    into,
)]
#[value(try_from = Self::new, from_str = Self::new,
        error = NameRejection, as_ref(deref), into_inner)]
pub struct Name(String);

fn trim(value: String) -> String { value.trim_ascii().to_owned() }
fn lowercase(mut value: String) -> String {
    value.make_ascii_lowercase();
    value
}
fn not_empty(value: &str) -> Result<(), NameError> {
    if value.is_empty() { Err(NameError::Empty) } else { Ok(()) }
}
fn allowed(value: &str) -> Result<(), NameError> {
    if value.bytes().all(|b| b.is_ascii_lowercase() || b == b'-') {
        Ok(())
    } else {
        Err(NameError::Invalid)
    }
}
#[derive(Debug, PartialEq, Eq, ergonomics::Error)]
pub enum NameError {
    #[error("name must not be empty")]
    Empty,
    #[error("name must contain lowercase ASCII letters or hyphens")]
    Invalid,
}

let value: Name = "  BILLING  ".parse()?;
assert_eq!(value.as_ref(), "billing");
let rejected: NameRejection = Name::new("  BILLING!  ").unwrap_err();
assert_eq!(rejected.value(), "billing!");
assert_eq!(rejected.error(), &NameError::Invalid);
let (candidate, error) = rejected.into_parts();
assert_eq!(candidate, "billing!");
assert_eq!(error, NameError::Invalid);
# Ok::<(), NameRejection>(())
```

## Keep ownership of a move-only value

```rust
struct Cause;
struct Resource(u8);
fn positive(value: &Resource) -> Result<(), Cause> {
    if value.0 > 0 { Ok(()) } else { Err(Cause) }
}
#[derive(ergonomics::Validated)]
#[validated(validate(positive), error = Cause)]
struct Positive(Resource);

let rejected = match Positive::new(Resource(0)) {
    Ok(_) => panic!("zero must fail"),
    Err(rejected) => rejected,
};
let (resource, _cause) = rejected.into_parts();
assert_eq!(resource.0, 0);
let accepted = match Positive::new(Resource(1)) {
    Ok(value) => value,
    Err(_) => panic!("positive must pass"),
};
assert_eq!(accepted.0.0, 1);
```

