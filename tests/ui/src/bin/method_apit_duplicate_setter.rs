struct Service;
#[ergonomics::builder]
impl Service {
    #[builder]
    fn run(&self, value: impl AsRef<str>) -> usize {
        value.as_ref().len()
    }
}
fn main() {
    let _ = Service
        .run_builder()
        .value("first")
        .value(String::from("second"));
}
