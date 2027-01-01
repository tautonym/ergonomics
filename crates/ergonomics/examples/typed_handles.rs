use std::marker::PhantomData;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

// A schema marker does not need Clone or Copy for its IDs to be copied.
struct Orders;

#[derive(ergonomics::Clone, ergonomics::Copy, ergonomics::Access)]
struct RequestId<Tag> {
    #[get(copy)]
    value: u64,
    tag: PhantomData<Tag>,
}

impl<Tag> RequestId<Tag> {
    fn new(value: u64) -> Self {
        Self {
            value,
            tag: PhantomData,
        }
    }
}

// A worker owns state and deliberately does not implement Clone.
struct Worker {
    name: String,
    completed: AtomicUsize,
}

#[derive(ergonomics::Clone, ergonomics::Value, ergonomics::Access)]
#[value(from)]
struct Shared<T> {
    #[get(deref)]
    inner: Arc<T>,
}

// Copying a view preserves its borrow without cloning the payload.
struct Payload(String);

#[derive(ergonomics::Clone, ergonomics::Copy, ergonomics::Access)]
struct View<'a, T: ?Sized> {
    #[get(copy)]
    value: &'a T,
}

#[derive(Debug, ergonomics::Error)]
#[error("attempt count must be greater than zero")]
struct InvalidAttempts;

struct Dispatch<'a, T> {
    id: RequestId<Orders>,
    worker: Shared<T>,
    message: View<'a, Payload>,
    attempts: u8,
}

#[ergonomics::builder]
impl<'a, T> Dispatch<'a, T> {
    #[builder]
    fn checked(
        id: RequestId<Orders>,
        worker: Shared<T>,
        message: View<'a, Payload>,
        #[builder(default = 3)] attempts: u8,
    ) -> Result<Self, InvalidAttempts> {
        if attempts == 0 {
            return Err(InvalidAttempts);
        }
        Ok(Self {
            id,
            worker,
            message,
            attempts,
        })
    }
}

fn main() -> Result<(), InvalidAttempts> {
    let worker: Shared<Worker> = Arc::new(Worker {
        name: String::from("orders-worker"),
        completed: AtomicUsize::new(0),
    })
    .into();
    let id = RequestId::<Orders>::new(42);
    let payload = Payload(String::from("order.created"));
    let view = View { value: &payload };

    let request = Dispatch::builder()
        .id(id)
        .worker(worker.clone())
        .message(view)
        .build()?;

    // Both the ID and the view remain usable after passing them by value.
    assert_eq!(id.value(), request.id.value());
    assert!(core::ptr::eq(view.value(), request.message.value()));
    assert!(core::ptr::eq(worker.inner(), request.worker.inner()));

    request
        .worker
        .inner()
        .completed
        .fetch_add(1, Ordering::Relaxed);
    println!(
        "Request {}: {} via {}, {} attempts",
        request.id.value(),
        request.message.value().0,
        request.worker.inner().name,
        request.attempts,
    );
    println!(
        "Shared completion count: {}",
        worker.inner().completed.load(Ordering::Relaxed),
    );

    let rejected = Dispatch::builder()
        .id(id)
        .worker(worker)
        .message(view)
        .attempts(0)
        .build();
    match rejected {
        Err(error) => println!("Rejected by the constructor: {error}"),
        Ok(_) => panic!("zero attempts must be rejected"),
    }
    Ok(())
}
