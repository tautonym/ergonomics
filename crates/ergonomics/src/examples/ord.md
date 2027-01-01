Order field values lexicographically.

## Use typed keys in an ordered map

```rust
use core::marker::PhantomData;
use std::collections::BTreeMap;

struct Order;

#[derive(
    ergonomics::PartialEq, ergonomics::Eq,
    ergonomics::PartialOrd, ergonomics::Ord,
)]
struct Id<Tag> {
    value: u64,
    tag: PhantomData<Tag>,
}

let key = |value| Id::<Order> { value, tag: PhantomData };
let orders = BTreeMap::from([(key(20), "queued"), (key(10), "sent")]);
let statuses: Vec<_> = orders.range(key(10)..key(20))
    .map(|(_, status)| *status)
    .collect();
assert_eq!(statuses, ["sent"]);
```

## Order variants by numeric discriminant

```rust
#[derive(
    ergonomics::PartialEq, ergonomics::Eq,
    ergonomics::PartialOrd, ergonomics::Ord,
)]
#[repr(u8)]
enum Priority {
    Routine = 20,
    Urgent = 5,
}

assert!(Priority::Urgent < Priority::Routine);
```

