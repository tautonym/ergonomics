struct Inner;
impl Inner {
    const fn value(&self) -> u8 {
        1
    }
}
struct Handle(Inner);
trait Read {
    fn value(&self) -> u8;
}
#[ergonomics::delegate(to = 0)]
impl Read for Handle {
    const fn value(&self) -> u8;
}
fn main() {}
