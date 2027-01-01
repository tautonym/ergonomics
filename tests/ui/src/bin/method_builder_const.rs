struct Service(u8);
#[ergonomics::builder]
impl Service {
    #[builder]
    const fn run(&self) -> u8 {
        self.0
    }
}
fn main() {}
