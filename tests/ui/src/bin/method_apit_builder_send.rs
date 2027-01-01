struct Service;
#[ergonomics::builder]
impl Service {
    #[builder]
    fn run(&self, apply: impl FnOnce()) {
        apply();
    }
}
fn main() {
    fn require_send<T: Send>(_: T) {}
    let service = Service;
    let value = std::rc::Rc::new(7);
    require_send(service.run_builder().apply(move || drop(value)));
}
