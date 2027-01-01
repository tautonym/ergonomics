use core::pin::Pin;
struct Inner;
struct Handle(Inner);
impl Inner {
    fn read(self: Pin<&Self>) {}
}
impl Handle {
    unsafe fn project(self: Pin<&Self>) -> Pin<&Inner> {
        Pin::new(&self.get_ref().0)
    }
}
#[ergonomics::delegate(to = 0)]
impl Handle {
    #[delegate(project = Self::project)]
    fn read(self: Pin<&Self>);
}
fn main() {}
