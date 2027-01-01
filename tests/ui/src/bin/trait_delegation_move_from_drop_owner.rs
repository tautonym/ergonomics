struct Inner;
impl Inner {
    fn value(self) {}
}
struct Handle(Inner);
impl Drop for Handle {
    fn drop(&mut self) {}
}
trait Read {
    fn value(self);
}
#[ergonomics::delegate(to = 0)]
impl Read for Handle {
    fn value(self);
}
fn main() {}
