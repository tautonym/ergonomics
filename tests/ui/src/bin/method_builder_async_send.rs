use std::rc::Rc;
struct Service(Rc<u8>);
#[ergonomics::builder]
impl Service {
    #[builder]
    async fn run(&self) -> u8 {
        *self.0
    }
}
fn send<T: Send>(_: T) {}
fn main() {
    let service = Service(Rc::new(1));
    send(service.run_builder().call());
}
