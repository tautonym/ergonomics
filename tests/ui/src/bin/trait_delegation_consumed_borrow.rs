struct Inner(String);
impl Inner {
    fn value(&self) -> &str {
        &self.0
    }
}
struct Handle(Inner);
trait Read<'a> {
    fn value(self) -> &'a str;
}
#[ergonomics::delegate(to = 0)]
impl<'a> Read<'a> for Handle {
    fn value(self) -> &'a str;
}
fn main() {}
