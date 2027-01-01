struct Inner;
struct Handle(Inner);
trait Read {
    fn value(&self, input: u8);
}
#[ergonomics::delegate(to = 0)]
impl Read for Handle {
    fn value(&self, #[cfg(any())] input: u8);
}
fn main() {}
