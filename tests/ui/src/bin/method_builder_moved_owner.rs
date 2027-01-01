struct Service(u8);
#[ergonomics::builder]
impl Service {
    #[builder]
    fn take(self) -> u8 {
        self.0
    }
}
fn main() {
    let service = Service(0);
    let pending = service.take_builder();
    let _value = service.0;
    drop(pending);
}
