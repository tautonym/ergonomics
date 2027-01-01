Define an extension trait and implement it for the selected type.

## Extend a standard type

Import the generated trait to make its methods available.

```rust
mod text {
    #[ergonomics::extension(pub TextExt)]
    impl str {
        fn has_text(&self) -> bool {
            !self.trim().is_empty()
        }

        fn prefixed(&self, prefix: &str) -> String {
            format!("{prefix}{self}")
        }
    }
}

use text::TextExt;

assert!("audit event".has_text());
assert!(!"  ".has_text());
assert_eq!("ready".prefixed("status: "), "status: ready");
assert!(<str as TextExt>::has_text("explicit"));
```

## Borrow from a generic slice

```rust
mod slices {
    #[ergonomics::extension(pub SliceExt)]
    impl<T> [T] {
        fn first_matching<'slice, F>(&'slice self, mut predicate: F) -> Option<&'slice T>
        where
            F: FnMut(&T) -> bool,
        {
            self.iter().find(|value| predicate(value))
        }
    }
}

use slices::SliceExt;

let values = vec![String::from("alpha"), String::from("beta")];
let selected = {
    let prefix = String::from("b");
    values.first_matching(|value| value.starts_with(prefix.as_str())).unwrap()
};
assert_eq!(selected, "beta");
assert!(core::ptr::eq(selected, &values[1]));
```

## Return the implementing type

```rust
mod vectors {
    #[ergonomics::extension(pub VecExt)]
    impl<T> Vec<T> {
        fn singleton(value: T) -> Self {
            vec![value]
        }

        fn and_push(mut self, value: T) -> Self {
            self.push(value);
            self
        }
    }
}

use vectors::VecExt;

let values = <Vec<u32> as VecExt<u32>>::singleton(7).and_push(9);
assert_eq!(values, [7, 9]);
```

## Await an operation

```rust
mod text {
    #[ergonomics::extension(pub AsyncTextExt)]
    impl str {
        async fn after(&self, ready: impl core::future::Future<Output = ()>) -> &str {
            ready.await;
            self
        }
    }
}

use text::AsyncTextExt;

# async fn example() {
let text = String::from("ready");
let selected = text.as_str().after(core::future::ready(())).await;
assert!(core::ptr::eq(selected, text.as_str()));
# }
```

## Use a const generic

```rust
#[ergonomics::extension(pub ArrayExt)]
impl<T, const N: usize> [T; N] {
    async fn first_after<'call>(
        &'call self,
        ready: impl core::future::Future<Output = ()>,
    ) -> Option<&'call T>
    where
        T: 'call,
    {
        ready.await;
        self.first()
    }
}
```

## Require a sendable future

Use an explicit `impl Future + Send` return type when callers need a `Send` guarantee.

```rust
use core::future::Future;

#[ergonomics::extension(pub ByteSliceExt)]
impl [u8] {
    fn length_later(&self) -> impl Future<Output = usize> + Send + '_ {
        async move { self.len() }
    }
}

fn require_send<F: Future + Send>(_: F) {}

fn check_contract<T: ByteSliceExt + ?Sized>(value: &T) {
    require_send(value.length_later());
}

check_contract(b"ready".as_slice());
```

