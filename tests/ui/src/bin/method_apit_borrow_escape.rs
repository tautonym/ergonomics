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
    let builder;
    {
        let text = String::from("local");
        builder = service.run_builder().value(text.as_str());
    }
    let _ = builder.call();
}
