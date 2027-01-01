use core::pin::Pin;
struct Inner;
struct Handle(Inner);
#[ergonomics::delegate(to = 0)]
impl Handle {
    #[delegate(project = |value| value)]
    fn read(self: Pin<&mut Self>);
}
fn main() {}
