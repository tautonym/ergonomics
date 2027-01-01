#![deny(deprecated)]
struct Service(u8);
#[ergonomics::builder]
impl Service {
    #[builder]
    #[deprecated(note = "use a newer operation")]
    fn run(&self) {}
}
fn main() {
    Service(0).run_builder().call();
}
