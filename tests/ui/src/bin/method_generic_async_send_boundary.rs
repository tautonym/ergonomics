use std::rc::Rc;

struct Owner<T>(T);

#[ergonomics::method]
async fn into_value<T>(owner: Owner<T>) -> T {
    owner.0
}

fn require_send<T: Send>(_value: T) {}

fn main() {
    require_send(Owner(Rc::new(1_u8)).into_value());
}
