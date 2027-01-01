struct Service(u8);
#[ergonomics::builder]
impl Service {
    #[builder]
    fn read_name(&self) {}
    #[builder]
    fn read__name(&self) {}
}
fn main() {}
