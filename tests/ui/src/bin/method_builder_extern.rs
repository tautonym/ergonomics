struct Service(u8);
#[ergonomics::builder]
impl Service {
    #[builder]
    extern "C" fn run(&self) {}
}
fn main() {}
