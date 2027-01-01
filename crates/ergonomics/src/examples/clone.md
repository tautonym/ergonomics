Require the complete field types to implement `Clone`.

## Share a handle without cloning its payload

```rust
use std::sync::Arc;

struct Connection {
    name: String,
}

#[derive(ergonomics::Clone)]
struct Handle<T> {
    inner: Arc<T>,
}

let handle = Handle {
    inner: Arc::new(Connection { name: "primary".into() }),
};
let cloned = handle.clone();
assert!(Arc::ptr_eq(&handle.inner, &cloned.inner));
assert_eq!(cloned.inner.name, "primary");
```

## Specify a bound for a recursive type

```rust
#[derive(ergonomics::Clone)]
#[clone(bound(T: core::clone::Clone))]
struct Node<T> {
    value: T,
    next: Option<Box<Self>>,
}

let node = Node {
    value: String::from("first"),
    next: Some(Box::new(Node { value: "second".into(), next: None })),
};
let copied = node.clone();
assert_eq!(copied.value, "first");
assert_eq!(copied.next.as_ref().unwrap().value, "second");
```

## Use a private trait as a bound

Explicit bounds replace inferred predicates. The type’s own constraints still apply.

```rust
#![deny(warnings)]
trait SnapshotValue: Clone {}
impl SnapshotValue for String {}

#[derive(ergonomics::Clone)]
#[clone(bound(T: SnapshotValue))]
struct Snapshot<T> {
    value: T,
}

let original = Snapshot { value: String::from("ready") };
let copied = original.clone();
assert_eq!(copied.value, "ready");
```

