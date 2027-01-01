struct Service(u8);
#[ergonomics::builder]
impl Service {
    #[builder]
    fn run(&self, #[builder(default = self.0)] value: u8) -> u8 {
        value
    }
}
fn main() {}
