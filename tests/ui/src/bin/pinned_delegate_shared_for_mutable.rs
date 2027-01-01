use core::pin::Pin;
struct Inner;
struct Handle(Inner);
impl Inner {
    fn read(self: Pin<&Self>) {}
}
impl Handle {
    fn project(self: Pin<&mut Self>) -> Pin<&Inner> {
        Pin::new(&self.get_mut().0)
    }
}
#[ergonomics::delegate(to = 0)]
impl Handle {
    #[delegate(project = Self::project)]
    fn read(self: Pin<&mut Self>);
}
fn main() {}
