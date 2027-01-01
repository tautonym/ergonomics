use core::pin::Pin;
struct Inner(u8);
impl Inner {
    fn value(self: Pin<&mut Self>) -> &mut u8 {
        &mut self.get_mut().0
    }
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
    fn value(self: Pin<&mut Self>) -> &mut u8;
}
fn main() {
    let mut handle = Handle(Inner(1));
    let first = Pin::new(&mut handle).value();
    let second = Pin::new(&mut handle).value();
    *first += *second;
}
