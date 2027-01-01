use std::future::Future;
use std::task::{Context, Waker};

struct Owner(u8);

#[ergonomics::method]
async fn change(owner: &mut Owner) {
    std::future::pending::<()>().await;
    owner.0 += 1;
}

fn main() {
    let mut owner = Owner(1);
    let mut future = std::pin::pin!(owner.change());
    let _ = Future::poll(future.as_mut(), &mut Context::from_waker(Waker::noop()));
    owner.0 = 2;
    drop(future);
}
