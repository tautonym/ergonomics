struct Service(u8);
#[ergonomics::builder]
impl Service {
    #[builder]
    fn run(&self, call: u8) -> u8 {
        call
    }
}
fn main() {}
