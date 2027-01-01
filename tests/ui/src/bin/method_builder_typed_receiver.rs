struct Service(u8);
#[ergonomics::builder]
impl Service {
    #[builder]
    fn run(self: std::pin::Pin<&Self>) {}
}
fn main() {}
