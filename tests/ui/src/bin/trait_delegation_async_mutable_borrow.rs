struct Inner;
impl Inner {
    async fn value(&mut self) {}
}
struct Handle(Inner);
trait Read {
    async fn value(&mut self);
}
#[ergonomics::delegate(to = 0)]
impl Read for Handle {
    async fn value(&mut self);
}
fn example() {
    let mut owner = Handle(Inner);
    let first = owner.value();
    let second = owner.value();
    drop((first, second));
}
fn main() {}
