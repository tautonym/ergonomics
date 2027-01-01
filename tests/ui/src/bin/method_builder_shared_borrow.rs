struct Service(u8);
#[ergonomics::builder]
impl Service {
    #[builder]
    fn read(&self) -> u8 {
        self.0
    }
}
fn main() {
    let mut service = Service(0);
    let pending = service.read_builder();
    service.0 = 2;
    let _ = pending.call();
}
