Copy a generic wrapper when its fields are copyable.

## Copy a borrowed view

The payload can be unsized and does not need to implement `Copy`.

```rust
#[derive(ergonomics::Clone, ergonomics::Copy)]
struct View<'a, T: ?Sized> {
    value: &'a T,
}

struct Payload(u8);
let payload = Payload(7);
let view = View { value: &payload };
let first = view;
let second = view;
assert!(core::ptr::eq(first.value, second.value));
assert_eq!(second.value.0, 7);
```

