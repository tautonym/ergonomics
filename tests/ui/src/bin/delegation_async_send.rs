use std::cell::Cell;
struct Inner;
impl Inner {
    async fn wait(&self) {}
}
struct Handle {
    inner: Inner,
    local: Cell<u8>,
}
#[ergonomics::delegate(to = inner)]
impl Handle {
    async fn wait(&self);
}
fn require_send<T: Send>(_: T) {}
fn main() {
    require_send(
        Handle {
            inner: Inner,
            local: Cell::new(0),
        }
        .wait(),
    );
}
