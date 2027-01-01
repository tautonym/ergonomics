struct Service(u8);
#[ergonomics::builder]
impl Service {
    #[builder]
    unsafe extern "C" fn run(&self, args: ...) {}
}
fn main() {}
