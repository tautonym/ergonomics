struct Service(u8);
#[ergonomics::builder]
impl Service {
    #[builder]
    fn run(&self) {}
    fn run_builder(&self) {}
}
fn main() {}
