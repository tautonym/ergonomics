struct Inner;
impl Inner {
    fn value(&self) -> Inner {
        Inner
    }
}
struct Handle(Inner);
trait Read {
    fn value(&self) -> Self;
}
#[ergonomics::delegate(to = 0)]
impl Read for Handle {
    fn value(&self) -> Self;
}
fn main() {}
