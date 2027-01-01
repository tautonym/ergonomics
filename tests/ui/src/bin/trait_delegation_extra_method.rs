struct Inner;
impl Inner {
    fn value(&self) -> u8 {
        1
    }
    fn extra(&self) {}
}
struct Handle(Inner);
trait Read {
    fn value(&self) -> u8;
}
#[ergonomics::delegate(to = 0)]
impl Read for Handle {
    fn value(&self) -> u8;
    fn extra(&self);
}
fn main() {}
