struct Service;
#[ergonomics::builder]
impl Service {
    #[builder]
    fn run(&self, #[builder(default = "events")] value: impl AsRef<str>) {
        let _ = value;
    }
}
fn main() {}
