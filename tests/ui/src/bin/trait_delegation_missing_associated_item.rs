struct Inner;
impl Inner {
    fn value(&self) -> u8 {
        1
    }
}
struct Handle(Inner);
trait Read {
    type Item;
    fn value(&self) -> u8;
}
#[ergonomics::delegate(to = 0)]
impl Read for Handle {
    fn value(&self) -> u8;
}
fn main() {}
