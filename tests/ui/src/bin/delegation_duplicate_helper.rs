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
    #[delegate(method = value)]
    #[delegate(method = value)]
    fn get(&self) -> u8;
}
fn main() {}
