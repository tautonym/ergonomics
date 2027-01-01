struct Service(u8);
#[ergonomics::builder]
impl Service {
    #[builder]
    fn run(&self, (left, right): (u8, u8)) -> u8 {
        left + right
    }
}
fn main() {}
