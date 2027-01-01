struct Service(u8);
#[ergonomics::builder]
impl Service {
    #[builder]
    fn run(&self, #[cfg(all())] value: u8) -> u8 {
        value
    }
}
fn main() {}
