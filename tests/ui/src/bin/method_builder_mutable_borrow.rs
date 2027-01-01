struct Service(u8);
#[ergonomics::builder]
impl Service {
    #[builder]
    fn set(&mut self, value: u8) {
        self.0 = value;
    }
}
fn main() {
    let mut service = Service(0);
    let first = service.set_builder();
    let second = service.set_builder();
    drop(second);
    first.value(1).call();
}
