#[derive(ergonomics::Patch)]
struct Model {
    #[patch]
    value: std::rc::Rc<u8>,
}
fn require_send<T: Send>(_: T) {}
fn main() {
    require_send(ModelPatch::new().value(std::rc::Rc::new(1)));
}
