Forward selected methods to another method or a component.

## Change the argument list

`args(...)` supplies the complete argument list for the target call.

```rust
struct Counter(u32);

#[ergonomics::delegate(to = self)]
impl Counter {
    #[delegate(method = add, args(1))]
    fn increment(&mut self);

    fn add(&mut self, amount: u32) { self.0 += amount; }
}

let mut counter = Counter(4);
counter.increment();
assert_eq!(counter.0, 5);
```

## Use a component method

```rust
struct Worker { ready: bool }
impl Worker {
    const fn ready(&self) -> bool { self.ready }
    fn stop(&mut self) { self.ready = false; }
    async fn stopped(&self) { assert!(!self.ready); }
}

struct Handle { worker: Worker }
#[ergonomics::delegate(to = worker)]
impl Handle {
    #[delegate(method = ready)]
    pub const fn is_ready(&self) -> bool;
    pub fn stop(&mut self);
    pub async fn stopped(&self);
}

let mut handle = Handle { worker: Worker { ready: true } };
assert!(handle.is_ready());
handle.stop();
assert!(!handle.is_ready());
```

## Implement selected trait methods

```rust
struct Rows<T> { inner: std::vec::IntoIter<T> }

#[ergonomics::delegate(to = inner)]
impl<T> Iterator for Rows<T> {
    type Item = T;

    fn next(&mut self) -> Option<Self::Item>;
}

let rows = Rows { inner: vec![2_u8, 3, 5].into_iter() };
assert_eq!(rows.sum::<u8>(), 10);
```

## Project a pinned receiver

The projection function supplies the pinned target.

```rust
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

struct Task<F: Future + ?Sized> { inner: Pin<Box<F>> }

impl<F: Future + ?Sized> Task<F> {
    fn project(self: Pin<&mut Self>) -> Pin<&mut F> {
        self.get_mut().inner.as_mut()
    }
}

#[ergonomics::delegate(to = inner)]
impl<F: Future + ?Sized> Future for Task<F> {
    type Output = F::Output;

    #[delegate(project = Self::project)]
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>;
}

let mut task = Task { inner: Box::pin(async { 42 }) };
let mut cx = Context::from_waker(Waker::noop());
assert_eq!(Pin::new(&mut task).poll(&mut cx), Poll::Ready(42));
```

