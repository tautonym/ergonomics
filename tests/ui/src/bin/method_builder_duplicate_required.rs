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
    service.set_builder().value(1).value(2).call();
}
