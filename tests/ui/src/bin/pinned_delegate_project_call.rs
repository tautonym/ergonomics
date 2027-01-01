use core::pin::Pin;
struct Inner;
struct Handle(Inner);
#[ergonomics::delegate(to = 0)]
impl Handle {
    #[delegate(project = make())]
    fn read(self: Pin<&mut Self>);
}
fn main() {}
