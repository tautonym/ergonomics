struct Service;
#[ergonomics::builder]
impl Service {
    #[builder]
    fn run<T>(&self, value: impl Into<T>) -> T {
        value.into()
    }
}
fn main() {
    let _ = Service.run_builder::<String, &str>();
}
