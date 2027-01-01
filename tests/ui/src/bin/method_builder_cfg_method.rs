struct Service(u8);
#[ergonomics::builder]
impl Service {
    #[builder]
    #[cfg(all())]
    fn run(&self) {}
}
fn main() {}
