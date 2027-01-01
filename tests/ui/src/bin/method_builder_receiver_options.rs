struct Service(u8);
#[ergonomics::builder]
impl Service {
    #[builder]
    fn run(#[builder(default)] &self) {}
}
fn main() {}
