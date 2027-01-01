use std::rc::Rc;
#[derive(Debug, ergonomics::Error)]
#[error("{0:?}")]
struct Failure(#[from(no_source)] Rc<u8>);
fn require_send<T: Send>(_: T) {}
fn main() {
    require_send(Failure::from(Rc::new(3)));
}
