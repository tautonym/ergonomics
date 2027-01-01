struct Service(u8);
#[ergonomics::builder]
impl Service {
    #[builder]
    fn set(&self, label: Option<u8>) -> Option<u8> {
        label
    }
}
fn main() {
    Service(0).set_builder().label(1).maybe_label(None).call();
}
