struct Service(u8);
#[ergonomics::builder]
impl Service {
    #[builder]
    async fn run(&mut self) {
        self.0 += 1;
    }
}
fn main() {
    let mut service = Service(0);
    let future = service.run_builder().call();
    service.0 = 2;
    drop(future);
}
