struct Service;
#[ergonomics::builder]
impl Service {
    #[builder]
    fn run(&self, apply: impl FnOnce() + Send) {
        apply();
    }
}
fn main() {
    let value = std::rc::Rc::new(7);
    let _ = Service.run_builder().apply(move || drop(value));
}
