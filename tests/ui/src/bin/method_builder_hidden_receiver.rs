struct Service(u8);
#[ergonomics::builder]
impl Service {
    #[builder]
    fn run(&self) {}
}
fn main() {
    let first = Service(0);
    let second = Service(1);
    first.run_builder().__ergonomics_receiver(&second).call();
}
