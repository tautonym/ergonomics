struct Service(u8);
#[ergonomics::builder]
impl Service {
    #[builder]
    fn run<'a>(&'a self) -> impl Iterator<Item = &'a u8> + use<'a> {
        std::iter::once(&self.0)
    }
}
fn main() {}
