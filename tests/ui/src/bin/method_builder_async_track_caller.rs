struct Service(u8);
#[ergonomics::builder]
impl Service {
    #[builder]
    #[track_caller]
    async fn run(&self) {}
}
fn main() {}
