use core::pin::Pin;
struct Handle<T>(T);
impl<T: Unpin> Handle<T> {
    fn project(self: Pin<&mut Self>) -> Pin<&mut T> {
        Pin::new(&mut self.get_mut().0)
    }
}
#[ergonomics::delegate(to = 0)]
impl<T: Unpin> Handle<T> {
    #[delegate(project = Self::project)]
    fn missing(self: Pin<&mut Self>);
}
fn main() {}
