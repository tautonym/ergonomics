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
    #[unknown]
    fn value(&self) -> u8;
}
fn main() {}
