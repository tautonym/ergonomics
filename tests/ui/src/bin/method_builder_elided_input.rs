struct Service(u8);
#[ergonomics::builder]
impl Service {
    #[builder]
    fn run(&self, value: &str) -> usize {
        value.len()
    }
}
fn main() {}
