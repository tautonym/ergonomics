Hash a value consistently with its fieldwise equality.

## Distinguish variants in a set

```rust
use std::collections::HashSet;

#[derive(ergonomics::PartialEq, ergonomics::Eq, ergonomics::Hash)]
enum Route<'a> {
    Default,
    Named(&'a str),
}

let name = String::from("audit.events");
let mut routes = HashSet::new();
assert!(routes.insert(Route::Named(name.as_str())));
assert!(!routes.insert(Route::Named("audit.events")));
assert!(routes.insert(Route::Default));
assert_eq!(routes.len(), 2);
```

## Override bounds on a recursive key

```rust
use std::collections::HashSet;

#[derive(ergonomics::PartialEq, ergonomics::Eq, ergonomics::Hash)]
#[partial_eq(bound(T: core::cmp::PartialEq))]
#[eq(bound(T: core::cmp::Eq))]
#[hash(bound(T: core::hash::Hash))]
struct Node<T> {
    value: T,
    next: Option<Box<Self>>,
}

let key = Node { value: String::from("root"), next: None };
let lookup = Node { value: String::from("root"), next: None };
let nodes = HashSet::from([key]);
assert!(nodes.contains(&lookup));
```

