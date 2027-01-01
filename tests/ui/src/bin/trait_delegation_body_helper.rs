struct Inner;
struct Handle(Inner);
trait Read {
    fn value(&self) -> u8;
    fn other(&self);
}
#[ergonomics::delegate(to = 0)]
impl Read for Handle {
    #[delegate(method = value)]
    fn value(&self) -> u8 {
        1
    }
    fn other(&self);
}
fn main() {}
