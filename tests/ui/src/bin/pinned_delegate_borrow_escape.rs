use core::pin::Pin;
struct Inner(u8);
impl Inner {
    fn value(self: Pin<&Self>) -> &u8 {
        &self.get_ref().0
    }
}
struct Handle(Inner);
impl Handle {
    fn project(self: Pin<&Self>) -> Pin<&Inner> {
        Pin::new(&self.get_ref().0)
    }
}
#[ergonomics::delegate(to = 0)]
impl Handle {
    #[delegate(project = Self::project)]
    fn value(self: Pin<&Self>) -> &u8;
}
fn leak() -> &'static u8 {
    let handle = Handle(Inner(1));
    Pin::new(&handle).value()
}
fn main() {}
