struct Service;
#[ergonomics::builder]
impl Service {
    #[builder]
    fn run(&self, apply: impl FnOnce(u8) -> usize) -> usize {
        apply(1)
    }
}
fn main() {
    let _ = Service.run_builder().apply(|text: String| text.len());
}
