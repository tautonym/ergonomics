Stage changes and apply them together to an owned record.

## Set, clear, or leave a field untouched

```rust
#[derive(ergonomics::Patch)]
struct Preferences {
    account_id: u64,
    #[patch]
    enabled: bool,
    #[patch(into)]
    label: Option<String>,
}

let original = Preferences { account_id: 7, enabled: true, label: None };
let patch = PreferencesPatch::new().enabled(false).label("Primary");
assert!(!patch.is_empty());
let updated = patch.apply(original);
assert_eq!(updated.account_id, 7);
assert!(!updated.enabled);
assert_eq!(updated.label.as_deref(), Some("Primary"));
let cleared = PreferencesPatch::new().clear_label().apply(updated);
assert!(cleared.label.is_none());
assert!(!cleared.enabled);
```

## Recover a rejected change and correct it

```rust
#[derive(ergonomics::Patch)]
#[patch(validate = Self::validate, error = &'static str)]
struct Limits {
    #[patch]
    minimum: u32,
    #[patch]
    maximum: u32,
    identity: String,
}

impl Limits {
    fn validate(&self) -> Result<(), &'static str> {
        if self.minimum > self.maximum {
            Err("minimum exceeds maximum")
        } else {
            Ok(())
        }
    }
}

let original = Limits { minimum: 2, maximum: 8, identity: "worker".into() };
let identity = original.identity.as_ptr();
let rejection = LimitsPatch::new().minimum(12).try_apply(original).err().unwrap();
assert_eq!(*rejection.error(), "minimum exceeds maximum");
assert_eq!(rejection.original().minimum, 2);
assert!(!rejection.patch().is_empty());
let (original, patch, reason) = rejection.into_parts();
assert_eq!(reason, "minimum exceeds maximum");
let updated = patch.maximum(20).try_apply(original).unwrap();
assert_eq!((updated.minimum, updated.maximum), (12, 20));
assert_eq!(updated.identity.as_ptr(), identity);
```

## Parse text from a lookup or a key-value pair

```rust
#[derive(ergonomics::Patch)]
#[patch(lookup(error = &'static str, pair))]
struct Limits {
    #[patch(key = "WORKER_BATCH", parse = number)]
    batch: usize,
}

fn number(key: &'static str, text: &str) -> Result<usize, &'static str> {
    text.parse().map_err(|_| key)
}

let patch = LimitsPatch::try_from_lookup(|key| {
    Ok((key == "WORKER_BATCH").then_some("64"))
}).unwrap();
let updated = patch.apply(Limits { batch: 16 });
assert_eq!(updated.batch, 64);

let direct = LimitsPatch::try_from_pair("WORKER_BATCH", "32").unwrap().unwrap();
assert_eq!(direct.apply(updated).batch, 32);
assert!(LimitsPatch::try_from_pair("UNKNOWN", "invalid").unwrap().is_none());
```

## Distinguish inner and outer optional values

```rust
#[derive(ergonomics::Patch)]
struct Nested {
    #[patch]
    note: Option<Option<String>>,
}

let original = Nested { note: Some(Some("old".into())) };
let unchanged = NestedPatch::default().apply(original);
assert_eq!(unchanged.note.as_ref().and_then(Option::as_deref), Some("old"));
let inner_none = NestedPatch::new().note(None).apply(unchanged);
assert_eq!(inner_none.note, Some(None));
let outer_none = NestedPatch::new().maybe_note(None).apply(inner_none);
assert_eq!(outer_none.note, None);
```

