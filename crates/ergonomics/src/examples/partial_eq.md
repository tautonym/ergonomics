Compare fields in declaration order and stop at the first mismatch.

## Compare typed keys

A marker type can distinguish key domains without implementing comparison or hashing.

```rust
use core::marker::PhantomData;
use std::collections::HashMap;

struct Order;

#[derive(ergonomics::PartialEq, ergonomics::Eq, ergonomics::Hash)]
struct Id<Tag> {
    value: u64,
    tag: PhantomData<Tag>,
}

let key = Id::<Order> { value: 42, tag: PhantomData };
let lookup = Id::<Order> { value: 42, tag: PhantomData };
let mut statuses = HashMap::new();
statuses.insert(key, "queued");
assert_eq!(statuses.get(&lookup), Some(&"queued"));
```

