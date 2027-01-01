struct Inner;
impl Inner {
    fn compare(&self, _: &Inner) -> bool {
        true
    }
}
struct Handle(Inner);
trait Compare {
    fn compare(&self, other: &Self) -> bool;
}
#[ergonomics::delegate(to = 0)]
impl Compare for Handle {
    fn compare(&self, other: &Self) -> bool;
}
fn main() {}
