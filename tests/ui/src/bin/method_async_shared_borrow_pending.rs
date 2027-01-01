use std::future::Future;
use std::task::{Context, Waker};

struct Owner(String);

#[ergonomics::method]
async fn read(owner: &Owner) -> &str {
    std::future::pending::<()>().await;
    &owner.0
}

fn main() {
    let mut owner = Owner(String::from("kept"));
    let mut future = std::pin::pin!(owner.read());
    let _ = Future::poll(future.as_mut(), &mut Context::from_waker(Waker::noop()));
    owner.0.clear();
    drop(future);
}
