struct Inner;
struct Handle(Inner);
trait Read {
    unsafe fn value(&self);
}
#[ergonomics::delegate(to = 0)]
impl Read for Handle {
    unsafe fn value(&self);
}
fn main() {}
