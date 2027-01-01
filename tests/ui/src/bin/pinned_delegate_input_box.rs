use core::pin::Pin;
struct Inner;
struct Handle(Inner);
impl Inner {
    fn read(self: Pin<&mut Self>) {}
}
impl Handle {
    fn project(self: Pin<&mut Self>) -> Pin<&mut Inner> {
        Pin::new(&mut self.get_mut().0)
    }
}
#[ergonomics::delegate(to = 0)]
impl Handle {
    #[delegate(project = Self::project)]
    fn read(self: Box<&mut Self>);
}
fn main() {}
