struct Service(u8);
#[ergonomics::builder]
impl Service {
    #[builder]
    #[expect(dead_code)]
    fn run(&self) {}
}
fn main() {}
