use std::future::Future;
use std::rc::Rc;

#[ergonomics::extension(pub LocalExt)]
impl Rc<u8> {
    async fn observed(self) -> u8 {
        std::future::pending::<()>().await;
        *self
    }
}

fn require_send<F: Future + Send>(_future: F) {}

fn main() {
    require_send(Rc::new(7).observed());
}
