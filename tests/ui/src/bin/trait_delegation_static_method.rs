struct Inner;
struct Handle(Inner);
trait Read {
    fn value() -> u8;
}
#[ergonomics::delegate(to = 0)]
impl Read for Handle {
    fn value() -> u8;
}
fn main() {}
