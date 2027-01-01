struct Service;
#[ergonomics::builder]
impl Service {
    #[builder]
    fn run(&self, #[builder(into)] value: impl Into<String>) {
        let _ = value;
    }
}
fn main() {}
