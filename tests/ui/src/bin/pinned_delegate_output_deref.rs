use core::pin::Pin;
struct Inner;
struct Handle(Inner);
struct Projected<'a>(Pin<&'a Inner>);
impl<'a> core::ops::Deref for Projected<'a> {
    type Target = Pin<&'a Inner>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl Inner {
    fn read(self: Pin<&Self>) {}
}
impl Handle {
    fn project(self: Pin<&Self>) -> Projected<'_> {
        Projected(Pin::new(&self.get_ref().0))
    }
}
#[ergonomics::delegate(to = 0)]
impl Handle {
    #[delegate(project = Self::project)]
    fn read(self: Pin<&Self>);
}
fn main() {}
