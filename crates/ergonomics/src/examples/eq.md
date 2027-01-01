Require a compatible `PartialEq` implementation and `Eq` for every field.

## Combine built-in derives and explicit bounds

```rust
#![deny(warnings)]
trait CopyValue: Copy {}
impl CopyValue for u16 {}
trait KeyValue: Eq {}
impl KeyValue for u16 {}

#[derive(Clone, PartialEq, ergonomics::Copy, ergonomics::Eq)]
#[copy(bound(T: CopyValue))]
#[eq(bound(T: KeyValue))]
struct Id<T>(T);

fn require_eq<T: Eq>(_: &T) {}
let id = Id(42_u16);
let copied = id;
require_eq(&id);
assert!(id == copied);
```

