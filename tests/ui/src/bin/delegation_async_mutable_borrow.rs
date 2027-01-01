struct Inner;
impl Inner {
    async fn wait(&mut self) {}
}
struct Handle {
    inner: Inner,
}
#[ergonomics::delegate(to = inner)]
impl Handle {
    async fn wait(&mut self);
}
fn main() {
    let mut handle = Handle { inner: Inner };
    let first = handle.wait();
    let second = handle.wait();
    drop((first, second));
}
