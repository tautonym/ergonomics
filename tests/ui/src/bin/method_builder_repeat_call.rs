struct Service(u8);
#[ergonomics::builder]
impl Service {
    #[builder]
    fn read(&self) -> u8 {
        self.0
    }
}
fn main() {
    let service = Service(0);
    let builder = service.read_builder();
    let _ = builder.call();
    let _ = builder.call();
}
