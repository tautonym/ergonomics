struct Service;
#[ergonomics::builder]
impl Service {
    #[builder]
    fn run(&self, value: impl AsRef<str> + 'static) -> usize {
        value.as_ref().len()
    }
}
fn main() {
    let text = String::from("local");
    let _ = Service.run_builder().value(text.as_str());
}
