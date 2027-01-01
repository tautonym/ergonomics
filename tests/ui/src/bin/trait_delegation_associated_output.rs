struct Inner;
impl Inner {
    fn value(&self) -> String {
        String::from("value")
    }
}
struct Handle(Inner);
trait Read {
    type Item;
    fn value(&self) -> Self::Item;
}
#[ergonomics::delegate(to = 0)]
impl Read for Handle {
    type Item = u8;
    fn value(&self) -> Self::Item;
}
fn main() {}
