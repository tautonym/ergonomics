Add named arguments to a function, method, or constructor.

The original call stays available. Each setter consumes the builder. Conversion
with `#[builder(into)]` happens at the setter. An async `.call()` evaluates
omitted defaults on first poll.

## Free functions

```rust
#[ergonomics::builder]
fn retry_delay(
    attempt: u32,
    #[builder(default = 100)] base_ms: u64,
    #[builder(default = 5_000)] ceiling_ms: u64,
) -> u64 {
    base_ms.saturating_mul(u64::from(attempt)).min(ceiling_ms)
}

let delay = retry_delay_builder().attempt(4).ceiling_ms(2_000).call();
assert_eq!(delay, 400);
assert_eq!(retry_delay(4, 100, 2_000), delay);
```

## Iterators and callbacks

Top-level `impl Trait` inputs are required. The setter infers their concrete types.

```rust
#[ergonomics::builder]
fn render<T>(
    items: impl IntoIterator<Item = T>,
    encode: impl FnMut(T) -> String,
) -> Vec<String> {
    items.into_iter().map(encode).collect()
}

let events = render_builder::<u16>()
    .items([1, 2])
    .encode(|id| format!("event-{id}"))
    .call();
assert_eq!(events, ["event-1", "event-2"]);
```

## Methods with borrowed receivers

```rust
#[derive(Default)]
pub struct Queue {
    items: Vec<String>,
}

#[ergonomics::builder]
impl Queue {
    #[builder]
    pub fn push(
        &mut self,
        #[builder(into)] value: String,
        #[builder(default = false)] urgent: bool,
    ) -> usize {
        if urgent {
            self.items.insert(0, value);
        } else {
            self.items.push(value);
        }
        self.items.len()
    }

    #[builder]
    pub fn first(&self) -> Option<&str> {
        self.items.first().map(String::as_str)
    }
}

let mut queue = Queue::default();
queue.push_builder().value("events").urgent(true).call();
assert_eq!(queue.first_builder().call(), Some("events"));
```

## Generic methods

```rust
#[derive(Default)]
struct Inbox {
    messages: Vec<String>,
}

#[ergonomics::builder]
impl Inbox {
    #[builder]
    fn append<T>(
        &mut self,
        items: impl IntoIterator<Item = T>,
        encode: impl FnMut(T) -> String,
    ) {
        self.messages.extend(items.into_iter().map(encode));
    }
}

let mut inbox = Inbox::default();
inbox.append_builder::<u16>()
    .items([1, 2])
    .encode(|item| item.to_string())
    .call();
assert_eq!(inbox.messages, ["1", "2"]);
```

## Constructors with inferred inputs

Select one synchronous associated constructor per impl. Its body handles
conversion and validation when `.build()` runs.

```rust
struct Service {
    name: String,
    ports: Vec<u16>,
}

#[ergonomics::builder]
impl Service {
    #[builder]
    fn new(
        name: impl Into<String>,
        ports: impl IntoIterator<Item = u16>,
    ) -> Self {
        Self {
            name: name.into(),
            ports: ports.into_iter().collect(),
        }
    }
}

let service = Service::builder()
    .name("metrics")
    .ports([8080, 8081])
    .build();
assert_eq!(service.name, "metrics");
assert_eq!(service.ports, [8080, 8081]);
```

## Fallible construction with borrowed data

```rust
#[derive(Debug, ergonomics::Error)]
#[error("window must be between 1 and {maximum}")]
struct BatchError {
    maximum: usize,
}

struct Batch<'a, T, const N: usize> {
    topic: &'a str,
    values: [T; N],
    window: usize,
}

#[ergonomics::builder]
impl<'a, T, const N: usize> Batch<'a, T, N> {
    #[builder]
    fn new(
        topic: &'a str,
        values: [T; N],
        #[builder(default = N)] window: usize,
    ) -> Result<Self, BatchError> {
        if window == 0 || window > N {
            return Err(BatchError { maximum: N });
        }
        Ok(Self { topic, values, window })
    }
}

let topic = String::from("audit.events");
let batch = Batch::builder()
    .topic(topic.as_str())
    .values([1, 2, 3])
    .build()
    .unwrap();
assert_eq!(batch.topic, "audit.events");
assert_eq!(batch.values, [1, 2, 3]);
assert_eq!(batch.window, 3);
```

## Constructor type parameters

Supply owner generics on the type and constructor generics on `builder`.

```rust
struct Snapshot<T>(T);

#[ergonomics::builder]
impl<T> Snapshot<T> {
    #[builder]
    fn new<U>(source: U) -> Self
    where
        U: Into<T>,
    {
        Self(source.into())
    }
}

let inferred = Snapshot::<String>::builder().source("audit").build();
let explicit = Snapshot::<String>::builder::<&str>().source("audit").build();
assert_eq!(inferred.0, explicit.0);
assert_eq!(explicit.0, "audit");
```

