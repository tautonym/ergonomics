struct Service(u8);
#[ergonomics::builder]
impl Service {
    #[builder]
    async fn run(&mut self, value: impl AsRef<str>) -> usize {
        value.as_ref().len()
    }
}
fn main() {
    let mut service = Service(0);
    let future = service.run_builder().value("events").call();
    service.0 = 7;
    drop(future);
}
