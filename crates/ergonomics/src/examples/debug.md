Choose which fields appear in debug output.

## Require a decision for each field

With `#[debug(explicit)]`, adding a field without a policy is a compile error.

```rust
#[derive(ergonomics::Debug)]
#[debug(explicit)]
struct Connection {
    #[debug(redact)]
    endpoint: String,
    #[debug(show)]
    tls: bool,
}

let connection = Connection {
    endpoint: "postgres://user:password@localhost/app".into(),
    tls: true,
};
assert_eq!(
    format!("{connection:?}"),
    r#"Connection { endpoint: "[redacted]", tls: true }"#,
);
```

## Redact a value without a Debug bound

```rust
#[derive(ergonomics::Debug)]
#[debug(explicit)]
struct Secret<T: ?Sized>(#[debug(redact)] T);

struct Credentials;
assert_eq!(format!("{:?}", Secret(Credentials)), r#"Secret("[redacted]")"#);
```

## Summarize a collection

`skip` marks the output with `..`. Use `omit` for silent omission.

```rust
#[derive(ergonomics::Debug)]
#[debug(explicit)]
struct Cache<T> {
    #[debug(summary = Vec::len)]
    entries: Vec<T>,
    #[debug(skip)]
    refresh_requested: bool,
}

struct Payload;
let cache = Cache { entries: vec![Payload, Payload], refresh_requested: false };
assert_eq!(format!("{cache:?}"), "Cache { entries: 2, .. }");
```

## Replace a variant with fixed text

The literal applies to compact and pretty output. Other formatting and serialization paths have their own rules.

```rust
#[derive(ergonomics::Debug)]
#[debug(explicit)]
enum Event<T> {
    Connected,
    #[debug(literal = "Notification([redacted])")]
    Notification(T),
}

struct Payload;
let event = Event::Notification(Payload);
assert_eq!(format!("{event:?}"), "Notification([redacted])");
assert_eq!(format!("{event:#?}"), "Notification([redacted])");
assert_eq!(format!("{:?}", Event::<Payload>::Connected), "Connected");
```

