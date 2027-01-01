use core::pin::Pin;
struct Inner;
struct Handle(Inner);
impl Inner {
    fn read(self: Pin<&Self>) {}
}
impl Handle {
    fn project(_: Pin<&Self>) -> Pin<&'static mut Inner> {
        Pin::new(Box::leak(Box::new(Inner)))
    }
}
#[ergonomics::delegate(to = 0)]
impl Handle {
    #[delegate(project = Self::project)]
    fn read(self: Pin<&Self>);
}
fn main() {}
