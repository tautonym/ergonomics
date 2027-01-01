use std::future::Future;

struct Owner(u8);

#[ergonomics::method]
async fn read(owner: &Owner) -> u8 {
    std::future::pending::<()>().await;
    owner.0
}

fn require_static<F: Future + 'static>(_future: F) {}

fn main() {
    let owner = Owner(7);
    require_static(owner.read());
}
