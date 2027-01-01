struct Service;
#[ergonomics::builder]
impl Service {
    #[builder]
    fn run(&self, value: impl AsRef<str>, count: usize) -> usize {
        value.as_ref().len() + count
    }
}
fn main() {
    let _ = Service.run_builder().value("events").call();
}
