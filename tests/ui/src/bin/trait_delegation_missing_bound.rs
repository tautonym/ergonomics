trait Read {
    fn value(&self) -> u8;
}
struct Handle<T>(T);
#[ergonomics::delegate(to = 0)]
impl<T> Read for Handle<T> {
    fn value(&self) -> u8;
}
fn main() {}
