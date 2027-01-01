struct Service;
#[ergonomics::builder]
impl Service {
    #[builder]
    fn run(&self, apply: impl FnOnce() -> u8) -> u8 {
        apply()
    }
}
fn main() {
    let _ = Service.run_builder().apply(|| "wrong");
}
