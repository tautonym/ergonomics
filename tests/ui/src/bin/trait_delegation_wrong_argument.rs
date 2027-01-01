struct Inner;
impl Inner {
    fn value(&self, value: u16) -> u16 {
        value
    }
}
struct Handle(Inner);
trait Read {
    fn value(&self, value: u8) -> u16;
}
#[ergonomics::delegate(to = 0)]
impl Read for Handle {
    fn value(&self, value: u16) -> u16;
}
fn main() {}
