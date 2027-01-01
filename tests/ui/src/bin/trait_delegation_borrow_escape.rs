struct Inner(String);
impl Inner {
    fn value(&self) -> &str {
        &self.0
    }
}
struct Handle(Inner);
trait Read {
    fn value(&self) -> &'static str;
}
#[ergonomics::delegate(to = 0)]
impl Read for Handle {
    fn value(&self) -> &'static str;
}
fn main() {}
