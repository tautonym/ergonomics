struct Service(u8);
#[ergonomics::builder]
impl Service {
    #[builder]
    async fn take(self) -> u8 {
        self.0
    }
}
fn main() {
    let service = Service(0);
    let future = service.take_builder().call();
    let _value = service.0;
    drop(future);
}
