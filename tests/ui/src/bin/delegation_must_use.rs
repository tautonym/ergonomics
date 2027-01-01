struct Inner;
impl Inner {
    fn value(&self) -> u8 {
        7
    }
}
struct Handle {
    inner: Inner,
}
#[ergonomics::delegate(to = inner)]
impl Handle {
    #[must_use]
    fn value(&self) -> u8;
}
#[deny(unused_must_use)]
fn main() {
    Handle { inner: Inner }.value();
}
