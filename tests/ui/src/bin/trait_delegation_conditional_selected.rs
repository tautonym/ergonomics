struct Inner;
struct Handle(Inner);
trait Read {
    fn value(&self) -> u8;
}
#[ergonomics::delegate(to = 0)]
impl Read for Handle {
    #[cfg(any())]
    fn value(&self) -> u8;
}
fn main() {}
