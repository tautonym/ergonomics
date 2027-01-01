struct Service(u8);
#[ergonomics::builder]
impl Service {
    #[builder]
    fn run(&self) {}
    #[builder]
    fn first() -> Self {
        Self(1)
    }
    #[builder]
    fn second() -> Self {
        Self(2)
    }
}
fn main() {}
