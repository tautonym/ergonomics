Read nested fields through methods with explicit return types.

## Borrow and copy from a component

Use `#[forward(field = name)]` when a method and its target field have different names.

```rust
struct Endpoint {
    address: String,
    retries: u32,
}

struct Client {
    endpoint: Endpoint,
}

#[ergonomics::forward(fields = endpoint, borrow)]
impl Client {
    fn address(&self) -> &str;
}

#[ergonomics::forward(fields = endpoint, copy)]
impl Client {
    const fn retries(&self) -> u32;
}

let client = Client {
    endpoint: Endpoint { address: "localhost:9092".into(), retries: 3 },
};
assert_eq!(client.address(), "localhost:9092");
assert_eq!(client.retries(), 3);
```

