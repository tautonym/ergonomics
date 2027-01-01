struct Service;
#[ergonomics::builder]
impl Service {
    #[builder]
    async fn run(&self, value: impl AsRef<str>) -> usize {
        value.as_ref().len()
    }
}
fn main() {
    let service = Service;
    let future;
    {
        let text = String::from("local");
        future = service.run_builder().value(text.as_str()).call();
    }
    drop(future);
}
