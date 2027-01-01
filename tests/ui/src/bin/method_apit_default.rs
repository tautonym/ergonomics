struct Service;
#[ergonomics::builder]
impl Service {
    #[builder]
    fn run(&self, #[builder(default)] value: impl AsRef<str>) {
        let _ = value;
    }
}
fn main() {}
