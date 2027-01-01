use core::pin::Pin;
struct Inner;
struct Handle(Inner);
type Hidden<'a, T> = Pin<&'a mut T>;
#[ergonomics::delegate(to = 0)]
impl Handle {
    #[delegate(project = Self::project)]
    fn read(self: Hidden<'_, Self>);
}
fn main() {}
