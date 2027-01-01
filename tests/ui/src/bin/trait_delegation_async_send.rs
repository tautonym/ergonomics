use std::future::Future;
use std::rc::Rc;
struct Inner(Rc<u8>);
impl Inner {
    async fn value(&self) -> u8 {
        *self.0
    }
}
struct Handle(Inner);
trait Read {
    fn value(&self) -> impl Future<Output = u8> + Send;
}
#[ergonomics::delegate(to = 0)]
impl Read for Handle {
    async fn value(&self) -> u8;
}
fn main() {}
