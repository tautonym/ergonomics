struct Service(u8);
#[ergonomics::builder]
impl Service {
    #[builder]
    fn run(&self, ref value: u8) -> u8 {
        *value
    }
}
fn main() {}
