struct Service(u8);
#[ergonomics::builder]
impl Service {
    #[builder]
    fn read(&self) -> &u8 {
        &self.0
    }
}
fn main() {
    let result = {
        let service = Service(0);
        service.read_builder().call()
    };
    let _ = result;
}
