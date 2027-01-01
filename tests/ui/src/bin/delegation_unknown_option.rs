struct Inner;
impl Inner {
    fn value(&self) -> u8 {
        7
    }
}
struct Handle {
    inner: Inner,
}
#[ergonomics::delegate(fields = inner)]
impl Handle {
    fn value(&self) -> u8;
}
fn main() {}
