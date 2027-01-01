struct Service;
#[ergonomics::builder]
impl Service {
    #[builder]
    fn run(self, value: impl AsRef<str>) -> usize {
        value.as_ref().len()
    }
}
fn main() {
    let service = Service;
    let builder = service.run_builder();
    let _ = service.run_builder();
    let _ = builder.value("events").call();
}
