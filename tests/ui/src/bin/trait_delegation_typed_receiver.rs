struct Inner;
struct Handle(Inner);
trait Read {
    fn value(self: core::pin::Pin<&mut Self>);
}
#[ergonomics::delegate(to = 0)]
impl Read for Handle {
    fn value(self: core::pin::Pin<&mut Self>);
}
fn main() {}
