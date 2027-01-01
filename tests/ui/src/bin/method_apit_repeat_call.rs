struct Service;
#[ergonomics::builder]
impl Service {
    #[builder]
    fn run(&self, value: impl AsRef<str>) -> usize {
        value.as_ref().len()
    }
}
fn main() {
    let service = Service;
    let builder = service.run_builder().value("events");
    let _ = builder.call();
    let _ = builder.call();
}
