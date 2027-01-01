Replace selected fields on an owned value.

## Validate an input before replacement

Checked updates consume the owner even on failure. Use [Patch](derive.Patch.html) to recover the original.

```rust
#[derive(ergonomics::With)]
struct ClientConfig {
    #[with(validate = positive, error = &'static str)]
    max_connections: u32,
    #[with(some, into, validate = not_blank, error = &'static str)]
    application_name: Option<String>,
}

fn positive(value: &u32) -> Result<(), &'static str> {
    if *value > 0 { Ok(()) } else { Err("connections must be positive") }
}

fn not_blank(value: &str) -> Result<(), &'static str> {
    if value.trim().is_empty() { Err("name must not be blank") } else { Ok(()) }
}

let config = ClientConfig { max_connections: 4, application_name: None }
    .with_max_connections(16)?
    .with_application_name("billing")?;
assert_eq!(config.max_connections, 16);
assert_eq!(config.application_name.as_deref(), Some("billing"));
assert_eq!(config.with_max_connections(0).err(), Some("connections must be positive"));
# Ok::<(), &'static str>(())
```

## Check the new value against the current record

```rust
#[derive(ergonomics::With)]
struct Budget {
    limit: u32,
    #[with(validate_with_owner = Self::within_limit, error = &'static str)]
    amount: u32,
}

impl Budget {
    fn within_limit(&self, amount: &u32) -> Result<(), &'static str> {
        if *amount <= self.limit { Ok(()) } else { Err("over budget") }
    }
}

let budget = Budget { limit: 10, amount: 3 }.with_amount(8)?;
assert_eq!(budget.amount, 8);
assert_eq!(budget.with_amount(11).err(), Some("over budget"));
# Ok::<(), &'static str>(())
```

