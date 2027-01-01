struct Inner;
impl Inner {
    fn value(&self) -> u8 {
        7
    }
}
struct Handle {
    inner: Inner,
}
#[ergonomics::delegate(to = inner, to = inner)]
impl Handle {
    fn value(&self) -> u8;
}
fn main() {}
