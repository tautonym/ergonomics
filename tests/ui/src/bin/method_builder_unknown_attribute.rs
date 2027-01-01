struct Service(u8);
#[ergonomics::builder]
impl Service {
    #[builder]
    #[unknown_active_attribute]
    fn run(&self) {}
}
fn main() {}
