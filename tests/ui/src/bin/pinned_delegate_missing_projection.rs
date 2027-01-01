use core::pin::Pin;
struct Inner;
struct Handle(Inner);
#[ergonomics::delegate(to = 0)]
impl Handle {
    fn read(self: Pin<&Self>);
}
fn main() {}
