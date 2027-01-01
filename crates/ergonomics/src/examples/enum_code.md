Map unit variants to canonical strings and accept explicit aliases.

## Parse aliases and emit canonical codes

Matching is exact, including case and whitespace.

```rust
#[derive(Debug, PartialEq, Eq, ergonomics::EnumCode)]
#[code(display, from_str)]
enum DeliveryMode {
    #[code("ordered", alias = "serial")]
    Ordered,
    #[code("parallel", alias = "concurrent")]
    Parallel,
}

const ORDERED: &str = DeliveryMode::Ordered.as_str();
let mode: DeliveryMode = "serial".parse().unwrap();
assert_eq!(mode, DeliveryMode::Ordered);
assert_eq!(mode.as_str(), ORDERED);
assert_eq!(mode.to_string(), "ordered");
assert_eq!(DeliveryMode::CODES, &["ordered", "parallel"]);
assert_eq!(DeliveryMode::parse_code("ORDERED"), None);
assert!(" ordered".parse::<DeliveryMode>().is_err());
```

## Index a counter array

Catalog indexes follow declaration order among enabled variants.

```rust
#[derive(ergonomics::EnumCode)]
#[code(catalog)]
enum Outcome {
    #[code("success")]
    Success,
    #[code("timeout")]
    Timeout,
}

let mut counts = [0_u64; Outcome::COUNT];
counts[Outcome::Timeout.index()] += 1;
let rows: Vec<_> = Outcome::ALL.into_iter()
    .map(|outcome| (outcome.as_str(), counts[outcome.index()]))
    .collect();
assert_eq!(rows, [("success", 0), ("timeout", 1)]);
assert_eq!(Outcome::from_index(1).unwrap().as_str(), "timeout");
assert!(Outcome::from_index(Outcome::COUNT).is_none());
```

## Keep the original input on failure

```rust
#[derive(ergonomics::EnumCode)]
enum Mode {
    #[code("safe")]
    Safe,
}

fn read_mode(input: &str) -> Result<Mode, &str> {
    Mode::parse_code(input).ok_or(input)
}

let input = String::from("future-mode");
let rejected = read_mode(&input).err().unwrap();
assert!(core::ptr::eq(rejected.as_ptr(), input.as_ptr()));
assert_eq!(rejected, "future-mode");
```

## Format codes and handle parse errors

```rust
#[derive(ergonomics::EnumCode)]
#[code(display, from_str)]
enum Status {
    #[code("ready")]
    Ready,
}

assert_eq!(format!("{:>8}", Status::Ready), "   ready");
assert_eq!(format!("{:.3}", Status::Ready), "rea");
let error: StatusParseError = "unknown".parse::<Status>().err().unwrap();
assert_eq!(error.to_string(), "unknown code for Status");
assert!(core::error::Error::source(&error).is_none());
```

