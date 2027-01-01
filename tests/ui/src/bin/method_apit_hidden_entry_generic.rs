struct Service;
#[ergonomics::builder]
impl Service {
    #[builder]
    fn run(&self, value: impl Into<String>) -> String {
        value.into()
    }
}
fn main() {
    let _ = Service.run_builder::<&str>();
}
