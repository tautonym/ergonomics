struct Service(u8);
#[ergonomics::builder]
impl Service {
    #[builder]
    fn run<'a>(self, value: &'a str) -> &str {
        value
    }
}
fn main() {}
