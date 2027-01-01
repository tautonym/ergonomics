use core::pin::Pin;
struct Inner;
struct Handle(Inner);
#[ergonomics::delegate(to = 0)]
impl Handle {
    #[delegate(method = read, method = read)]
    fn read(self: Pin<&mut Self>);
}
fn main() {}
