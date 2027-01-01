use std::future::Future;
use std::rc::Rc;

struct Owner;

#[ergonomics::method]
async fn read(_owner: &Owner, value: Rc<u8>) -> u8 {
    std::future::pending::<()>().await;
    *value
}

fn require_send<F: Future + Send>(_future: F) {}

fn main() {
    let owner = Owner;
    require_send(owner.read(Rc::new(7)));
}
