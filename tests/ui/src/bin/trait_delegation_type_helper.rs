struct Inner;
struct Handle(Inner);
trait Read {
    type Item;
    fn value(&self) -> Self::Item;
}
#[ergonomics::delegate(to = 0)]
impl Read for Handle {
    #[delegate(method = value)]
    type Item = u8;
    fn value(&self) -> Self::Item;
}
fn main() {}
