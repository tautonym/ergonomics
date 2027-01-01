struct Inner;
struct Handle(Inner);
unsafe trait Read {
    fn value(&self);
}
#[ergonomics::delegate(to = 0)]
unsafe impl Read for Handle {
    fn value(&self);
}
fn main() {}
