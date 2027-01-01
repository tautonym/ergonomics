use core::marker::PhantomPinned;
use core::pin::Pin;
struct Inner(PhantomPinned);
impl Inner {
    fn read(self: Pin<&mut Self>) {}
}
struct Handle(Inner);
impl Handle {
    fn project(self: Pin<&mut Self>) -> Pin<&mut Inner> {
        Pin::new(&mut self.get_mut().0)
    }
}
#[ergonomics::delegate(to = 0)]
impl Handle {
    #[delegate(project = Self::project)]
    fn read(self: Pin<&mut Self>);
}
fn main() {}
