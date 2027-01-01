struct Service(u8);
#[ergonomics::builder]
impl Service {
    #[builder]
    fn set(&self, #[builder(required)] label: Option<u8>) -> Option<u8> {
        label
    }
}
fn main() {
    Service(0).set_builder().call();
}
