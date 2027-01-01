struct Inner;
struct Handle(Inner);
trait Read {
    fn value(&self);
}
#[ergonomics::delegate(to = 0)]
impl !Read for Handle {
    fn value(&self);
}
fn main() {}
