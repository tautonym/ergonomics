struct Service(u8);
#[ergonomics::builder]
impl Service {
    #[builder]
    unsafe fn run(&self) {}
}
fn main() {}
